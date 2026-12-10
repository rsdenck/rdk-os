//! Kernel-side service restart supervisor (M005 foundation).
//!
//! This registry keeps a bounded restart specification for a process. It is
//! an interim kernel service, not yet the userspace init supervisor described
//! by the roadmap.

use core::cell::UnsafeCell;

pub const MAX_SERVICES: usize = 16;
pub const MAX_SERVICE_HANDLES: usize = 4;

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
    pub base: usize,
    pub image: &'static [u8],
    pub args: [usize; 3],
    pub handles: [HandleGrant; MAX_SERVICE_HANDLES],
    pub handle_count: usize,
    pub attempt: u8,
}

#[derive(Clone, Copy)]
struct Service {
    used: bool,
    pid: u32,
    base: usize,
    image: &'static [u8],
    args: [usize; 3],
    handles: [HandleGrant; MAX_SERVICE_HANDLES],
    handle_count: usize,
    attempts: u8,
    restart_limit: u8,
}

impl Service {
    const EMPTY: Self = Self {
        used: false,
        pid: 0,
        base: 0,
        image: &[],
        args: [0; 3],
        handles: [HandleGrant::EMPTY; MAX_SERVICE_HANDLES],
        handle_count: 0,
        attempts: 0,
        restart_limit: 0,
    };
}

struct Registry(UnsafeCell<[Service; MAX_SERVICES]>);
unsafe impl Sync for Registry {}
static SERVICES: Registry = Registry(UnsafeCell::new([Service::EMPTY; MAX_SERVICES]));

pub fn register(
    pid: u32,
    base: usize,
    image: &'static [u8],
    args: [usize; 3],
    handles: &[HandleGrant],
    restart_limit: u8,
) -> bool {
    if pid == 0 || image.is_empty() || handles.len() > MAX_SERVICE_HANDLES {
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
            base,
            image,
            args,
            handles: grants,
            handle_count: handles.len(),
            attempts: 0,
            restart_limit,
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
                return;
            }
        }
    }
}

/// Return a bounded restart plan after an unexpected userspace fault.
pub fn faulted(pid: u32) -> Option<RestartPlan> {
    unsafe {
        for (slot, service) in (&mut *SERVICES.0.get()).iter_mut().enumerate() {
            if !service.used || service.pid != pid {
                continue;
            }
            if service.attempts >= service.restart_limit {
                *service = Service::EMPTY;
                return None;
            }
            service.attempts += 1;
            service.pid = 0; // prevent a second concurrent restart request
            return Some(RestartPlan {
                slot,
                old_pid: pid,
                base: service.base,
                image: service.image,
                args: service.args,
                handles: service.handles,
                handle_count: service.handle_count,
                attempt: service.attempts,
            });
        }
    }
    None
}

pub fn restarted(slot: usize, pid: u32) -> bool {
    if slot >= MAX_SERVICES || pid == 0 { return false; }
    unsafe {
        let service = &mut (*SERVICES.0.get())[slot];
        if !service.used || service.pid != 0 { return false; }
        service.pid = pid;
    }
    true
}

pub fn restart_failed(slot: usize) {
    if slot < MAX_SERVICES {
        unsafe { (*SERVICES.0.get())[slot] = Service::EMPTY; }
    }
}

