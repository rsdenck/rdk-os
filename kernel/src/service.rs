//! Kernel registry and restart executor for M005 services.
//!
//! Fault events are delivered to the registered userspace init. The init
//! chooses whether to request the bounded restart operation through syscall 13.

use core::cell::UnsafeCell;

pub const MAX_SERVICES: usize = 16;
pub const MAX_SERVICE_HANDLES: usize = 4;
pub const MAX_RESTART_ATTEMPTS: u8 = 1;
pub const EVENT_MESSAGE_SIZE: usize = 8;
pub const EVENT_FAULT: u32 = 1;
pub const EVENT_RESTARTS_EXHAUSTED: u32 = 2;
pub const RESTART_BACKOFF_BASE_TICKS: u64 = 100_000; // 10 ms on QEMU virt's 10 MHz timebase
const RESTART_BACKOFF_MAX_SHIFT: u32 = 6;

#[derive(Clone, Copy)]
pub enum RestartRequest {
    Denied,
    Backoff,
    Ready(RestartPlan),
}

fn monotonic_ticks() -> u64 {
    #[cfg(target_arch = "riscv64")]
    {
        let ticks;
        unsafe { core::arch::asm!("rdtime {0}", out(reg) ticks, options(nomem, nostack)) };
        ticks
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        0
    }
}

fn backoff_ticks(completed_attempts: u8) -> u64 {
    let shift = (completed_attempts as u32).min(RESTART_BACKOFF_MAX_SHIFT);
    RESTART_BACKOFF_BASE_TICKS.saturating_mul(1u64 << shift)
}

#[derive(Clone, Copy)]
pub struct HandleGrant {
    pub endpoint_id: u32,
    pub rights: u8,
}

impl HandleGrant {
    pub const EMPTY: Self = Self { endpoint_id: 0, rights: 0 };
}

#[derive(Clone, Copy)]
pub struct RestartPlan {
    pub slot: usize,
    pub old_pid: u32,
    pub image: &'static [u8],
    pub args: [usize; 3],
    pub handles: [HandleGrant; MAX_SERVICE_HANDLES],
    pub handle_count: usize,
    pub attempt: u8,
}

#[derive(Clone, Copy)]
pub struct FaultNotice {
    pub supervisor_pid: u32,
    pub event_endpoint_id: u32,
    pub event_kind: u32,
    pub service_pid: u32,
}

#[derive(Clone, Copy)]
struct Service {
    used: bool,
    pid: u32,
    image: &'static [u8],
    args: [usize; 3],
    handles: [HandleGrant; MAX_SERVICE_HANDLES],
    handle_count: usize,
    attempts: u8,
    restart_limit: u8,
    supervisor_pid: u32,
    event_endpoint_id: u32,
    fault_pending: bool,
    restart_ready_at: u64,
}

impl Service {
    const EMPTY: Self = Self {
        used: false,
        pid: 0,
        image: &[],
        args: [0; 3],
        handles: [HandleGrant::EMPTY; MAX_SERVICE_HANDLES],
        handle_count: 0,
        attempts: 0,
        restart_limit: 0,
        supervisor_pid: 0,
        event_endpoint_id: 0,
        fault_pending: false,
        restart_ready_at: 0,
    };
}

struct Registry(UnsafeCell<[Service; MAX_SERVICES]>);
unsafe impl Sync for Registry {}
static SERVICES: Registry = Registry(UnsafeCell::new([Service::EMPTY; MAX_SERVICES]));

pub fn register(
    pid: u32,
    image: &'static [u8],
    args: [usize; 3],
    handles: &[HandleGrant],
    restart_limit: u8,
    supervisor_pid: u32,
    event_endpoint_id: u32,
) -> bool {
    if pid == 0 || supervisor_pid == 0 || event_endpoint_id == 0 || image.is_empty() || handles.len() > MAX_SERVICE_HANDLES {
        return false;
    }
    unsafe {
        let services = &mut *SERVICES.0.get();
        let Some(slot) = services.iter().position(|service| !service.used) else { return false };
        let mut grants = [HandleGrant::EMPTY; MAX_SERVICE_HANDLES];
        grants[..handles.len()].copy_from_slice(handles);
        services[slot] = Service {
            used: true,
            pid,
            image,
            args,
            handles: grants,
            handle_count: handles.len(),
            attempts: 0,
            restart_limit,
            supervisor_pid,
            event_endpoint_id,
            fault_pending: false,
            restart_ready_at: 0,
        };
    }
    true
}

/// Mark a clean exit as final. Only faults are automatically restarted.
pub fn clean_exit(pid: u32) {
    unsafe {
        for service in &mut *SERVICES.0.get() {
            if service.used && service.pid == pid {
                *service = Service::EMPTY;
                break;
            }
        }
    }
    crate::ipc::collect_orphans();
}

/// Keep restart-granted endpoints alive while a registered service is
/// fault-pending or between its old and replacement process instances.
pub fn retains_endpoint(endpoint_id: u32) -> bool {
    unsafe {
        (&*SERVICES.0.get()).iter().any(|service| {
            service.used && service.handles[..service.handle_count]
                .iter().any(|grant| grant.endpoint_id == endpoint_id)
        })
    }
}

/// Notify the registered supervisor of a fault or exhausted restart budget.
pub fn faulted(pid: u32) -> Option<FaultNotice> {
    unsafe {
        for service in (&mut *SERVICES.0.get()).iter_mut() {
            if !service.used || service.pid != pid {
                continue;
            }
            if service.fault_pending {
                return None;
            }
            let exhausted = service.attempts >= service.restart_limit;
            let notice = FaultNotice {
                supervisor_pid: service.supervisor_pid,
                event_endpoint_id: service.event_endpoint_id,
                event_kind: if exhausted { EVENT_RESTARTS_EXHAUSTED } else { EVENT_FAULT },
                service_pid: pid,
            };
            if exhausted {
                // Retire the service before notifying userspace, so stale or
                // duplicated requests cannot revive an exhausted instance.
                *service = Service::EMPTY;
            } else {
                service.fault_pending = true;
                service.restart_ready_at = monotonic_ticks().wrapping_add(backoff_ticks(service.attempts));
            }
            return Some(notice);
        }
    }
    None
}

/// Accept a restart decision only from the registered userspace supervisor.
pub fn request_restart(supervisor_pid: u32, service_pid: u32) -> RestartRequest {
    unsafe {
        for (slot, service) in (&mut *SERVICES.0.get()).iter_mut().enumerate() {
            if !service.used || service.pid != service_pid {
                continue;
            }
            if service.supervisor_pid != supervisor_pid || !service.fault_pending ||
                service.attempts >= service.restart_limit
            {
                return RestartRequest::Denied;
            }
            if (monotonic_ticks().wrapping_sub(service.restart_ready_at) as i64) < 0 {
                return RestartRequest::Backoff;
            }
            return RestartRequest::Ready(RestartPlan {
                slot,
                old_pid: service_pid,
                image: service.image,
                args: service.args,
                handles: service.handles,
                handle_count: service.handle_count,
                attempt: service.attempts + 1,
            });
        }
    }
    RestartRequest::Denied
}

#[cfg(test)]
mod tests {
    use super::{backoff_ticks, faulted, register, request_restart, restart_deferred, RestartRequest, RESTART_BACKOFF_BASE_TICKS, RESTART_BACKOFF_MAX_SHIFT};

    #[test]
    fn restart_backoff_grows_exponentially_and_is_capped() {
        assert_eq!(backoff_ticks(0), RESTART_BACKOFF_BASE_TICKS);
        assert_eq!(backoff_ticks(1), RESTART_BACKOFF_BASE_TICKS * 2);
        assert_eq!(backoff_ticks(2), RESTART_BACKOFF_BASE_TICKS * 4);
        assert_eq!(backoff_ticks(20), RESTART_BACKOFF_BASE_TICKS * (1 << RESTART_BACKOFF_MAX_SHIFT));
    }

    #[test]
    fn retryable_restart_failure_preserves_pending_state_and_budget() {
        static IMAGE: [u8; 1] = [0];
        assert!(register(700, &IMAGE, [0; 3], &[], 1, 701, 702));
        assert!(faulted(700).is_some());

        // Host tests have a fixed clock. Expire the initial backoff directly,
        // then simulate an allocation failure and verify the retry state.
        unsafe { (*super::SERVICES.0.get())[0].restart_ready_at = 0; }
        let first = match request_restart(701, 700) {
            RestartRequest::Ready(plan) => plan,
            _ => panic!("first request should be ready"),
        };
        assert_eq!(first.attempt, 1);
        assert!(restart_deferred(first.slot, first.old_pid));
        assert!(matches!(request_restart(701, 700), RestartRequest::Backoff));

        unsafe {
            let service = &mut (*super::SERVICES.0.get())[first.slot];
            assert!(service.used);
            assert_eq!(service.pid, 700);
            assert!(service.fault_pending);
            assert_eq!(service.attempts, 0);
            service.restart_ready_at = 0;
        }
        let retry = match request_restart(701, 700) {
            RestartRequest::Ready(plan) => plan,
            _ => panic!("deferred request should be retryable"),
        };
        assert_eq!(retry.attempt, 1, "failed allocation must not consume budget");
        unsafe {
            let service = &(*super::SERVICES.0.get())[retry.slot];
            assert!(service.fault_pending);
            assert_eq!(service.attempts, 0);
        }
    }
}

pub fn restarted(slot: usize, old_pid: u32, pid: u32) -> bool {
    if slot >= MAX_SERVICES || pid == 0 { return false; }
    unsafe {
        let service = &mut (*SERVICES.0.get())[slot];
        if !service.used || service.pid != old_pid || !service.fault_pending ||
            service.attempts >= service.restart_limit
        { return false; }
        service.attempts += 1;
        service.pid = pid;
        service.fault_pending = false;
    }
    true
}

/// Defer a retryable allocation failure without consuming the restart budget.
pub fn restart_deferred(slot: usize, old_pid: u32) -> bool {
    if slot >= MAX_SERVICES { return false; }
    unsafe {
        let service = &mut (*SERVICES.0.get())[slot];
        if !service.used || service.pid != old_pid || !service.fault_pending {
            return false;
        }
        service.restart_ready_at = monotonic_ticks().wrapping_add(backoff_ticks(0));
    }
    true
}

pub fn restart_failed(slot: usize, old_pid: u32) {
    if slot < MAX_SERVICES {
        let removed = unsafe {
            let service = &mut (*SERVICES.0.get())[slot];
            if service.used && service.pid == old_pid && service.fault_pending {
                *service = Service::EMPTY;
                true
            } else { false }
        };
        if removed { crate::ipc::collect_orphans(); }
    }
}

