//! proc.rs — Gerenciamento de processos (Marco 4).
//!
//! Estruturas de controle de processo (PCB) e alocação de PID.

use crate::uart::{uart_write_str, uart_write_hex};

// Estados de processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcState {
    Unused,
    Ready,
    Running,
    Blocked,
    Exited,
}

/// Contexto de CPU (registradores salvos na troca de contexto).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TrapFrame {
    pub ra: usize, pub sp: usize, pub gp: usize, pub tp: usize,
    pub t0: usize, pub t1: usize, pub t2: usize,
    pub s0: usize, pub s1: usize, pub s2: usize, pub s3: usize,
    pub s4: usize, pub s5: usize, pub s6: usize, pub s7: usize,
    pub s8: usize, pub s9: usize, pub s10: usize, pub s11: usize,
    pub a0: usize, pub a1: usize, pub a2: usize, pub a3: usize,
    pub a4: usize, pub a5: usize, pub a6: usize, pub a7: usize,
    pub sepc: usize, pub sstatus: usize, pub stval: usize, pub scause: usize,
    pub t3: usize, pub t4: usize, pub t5: usize, pub t6: usize,
}

const _: () = {
    assert!(core::mem::offset_of!(TrapFrame, scause) == 240);
    assert!(core::mem::offset_of!(TrapFrame, t3) == 248);
    assert!(core::mem::size_of::<TrapFrame>() == 280);
};

impl TrapFrame {
    pub const fn zeroed() -> Self {
        TrapFrame {
            ra: 0, sp: 0, gp: 0, tp: 0,
            t0: 0, t1: 0, t2: 0,
            s0: 0, s1: 0, s2: 0, s3: 0, s4: 0, s5: 0, s6: 0, s7: 0,
            s8: 0, s9: 0, s10: 0, s11: 0,
            a0: 0, a1: 0, a2: 0, a3: 0, a4: 0, a5: 0, a6: 0, a7: 0,
            sepc: 0, sstatus: 0, stval: 0, scause: 0,
            t3: 0, t4: 0, t5: 0, t6: 0,
        }
    }
}

/// Um processo no sistema.
pub struct Process {
    pub pid: u32,
    pub state: ProcState,
    pub tf: TrapFrame,
    pub pending: u32,
    pub wait_endpoint: Option<u32>,
    pub user_region: Option<crate::user_mem::UserRegion>,
    // The non-copyable owner is dropped when this PCB leaves PROC_TABLE.
    pub(crate) frames: Option<crate::mem::Frames>,
    pub handle_table: HandleTable,
}

impl Process {
    pub fn new(pid: u32) -> Self {
        Process {
            pid,
            state: ProcState::Unused,
            tf: TrapFrame::zeroed(),
            pending: 0,
            wait_endpoint: None,
            user_region: None,
            frames: None,
            handle_table: HandleTable::new(),
        }
    }
}

/// Direitos de um handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HandleRight {
    Read = 1,
    Write = 2,
    Send = 4,
    Receive = 8,
    Delegate = 16,
    Revoke = 32,
}

impl HandleRight {
    pub fn all() -> u8 {
        Self::Read as u8 | Self::Write as u8 | Self::Send as u8 | Self::Receive as u8 | Self::Delegate as u8 | Self::Revoke as u8
    }
}

pub fn has_right(rights: u8, right: HandleRight) -> bool {
    rights & right as u8 != 0
}

/// Um handle para um endpoint IPC com direitos explícitos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    pub id: u32,
    pub endpoint_id: u32,
    pub rights: u8,
    pub owner_pid: u32,
}

/// Número máximo de handles por processo.
const MAX_HANDLES_PER_PROCESS: usize = 64;

/// Gerenciador de handles de um processo.
#[derive(Debug, Clone)]
pub struct HandleTable {
    handles: [Option<Handle>; MAX_HANDLES_PER_PROCESS],
    grants: [Option<GrantOrigin>; MAX_HANDLES_PER_PROCESS],
    next_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GrantOrigin {
    grantor_pid: u32,
    source_handle_id: u32,
}

impl HandleTable {
    pub fn new() -> Self {
        HandleTable {
            handles: [None; MAX_HANDLES_PER_PROCESS],
            grants: [None; MAX_HANDLES_PER_PROCESS],
            next_id: 1,
        }
    }

    pub fn add(&mut self, handle: Handle) -> Option<u32> {
        let next_id = self.next_id.checked_add(1)?;
        for i in 0..MAX_HANDLES_PER_PROCESS {
            if self.handles[i].is_none() {
                self.handles[i] = Some(handle);
                self.handles[i].as_mut().unwrap().id = self.next_id;
                self.grants[i] = None;
                self.next_id = next_id;
                return Some(self.handles[i].unwrap().id);
            }
        }
        None
    }

    pub fn get(&self, id: u32) -> Option<&Handle> {
        self.handles.iter().find_map(|h| {
            if h.as_ref().map_or(false, |h| h.id == id) {
                h.as_ref()
            } else {
                None
            }
        })
    }

    pub fn remove(&mut self, id: u32) -> Option<Handle> {
        for i in 0..MAX_HANDLES_PER_PROCESS {
            if self.handles[i].is_some() && self.handles[i].unwrap().id == id {
                self.grants[i] = None;
                return self.handles[i].take();
            }
        }
        None
    }

    pub fn clear(&mut self) {
        for i in 0..MAX_HANDLES_PER_PROCESS {
            self.handles[i] = None;
            self.grants[i] = None;
        }
        self.next_id = 1;
    }
}

/// Número máximo de processos simultâneos.
pub const MAX_PROCS: usize = 64;

/// Contador atômico para alocação de PID.
static PROCS: [core::sync::atomic::AtomicU32; MAX_PROCS] =
    [const { core::sync::atomic::AtomicU32::new(0) }; MAX_PROCS];
static NEXT_PID: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(1);

fn alloc_process_slot() -> Option<(usize, u32)> {
    for i in 0..MAX_PROCS {
        if PROCS[i].load(core::sync::atomic::Ordering::SeqCst) == 0 {
            // The scheduler and process table are currently single-hart and
            // serialized in M-mode. PIDs remain monotonic when a slot is reused.
            let pid = NEXT_PID.fetch_update(
                core::sync::atomic::Ordering::SeqCst,
                core::sync::atomic::Ordering::SeqCst,
                |next| next.checked_add(1),
            ).ok()?;
            PROCS[i].store(pid, core::sync::atomic::Ordering::SeqCst);
            return Some((i, pid));
        }
    }
    None
}

fn free_pid(index: usize) {
    PROCS[index].store(0, core::sync::atomic::Ordering::SeqCst);
}

/// Variável global para o PID do processo atual.
static mut CURRENT_PID: u32 = u32::MAX;

pub fn current_pid() -> u32 {
    unsafe { CURRENT_PID }
}

pub fn set_current_pid(pid: u32) {
    unsafe { CURRENT_PID = pid; }
}

/// Tabela de processos (acesso público para o kernel).
pub static mut PROC_TABLE: [Option<Process>; MAX_PROCS] = [const { None }; MAX_PROCS];

pub fn init() {
    // Nada a inicializar inicialmente.
}

pub fn proc_create() -> Option<u32> {
    let (index, pid) = alloc_process_slot()?;
    unsafe {
        PROC_TABLE[index] = Some(Process::new(pid));
    }
    Some(pid)
}

/// Release a process on the scheduler hart after its final transition to M-mode.
pub fn proc_exit(pid: u32) {
    let Some(index) = (0..MAX_PROCS).find(|&index| unsafe {
        PROC_TABLE[index].as_ref().is_some_and(|process| process.pid == pid)
    }) else { return };
    // Dynamic slots are scrubbed by Frames::drop. Fixed slots need explicit clearing.
    let fixed = unsafe { PROC_TABLE[index].as_ref().filter(|p| p.frames.is_none())
        .and_then(|process| process.user_region) };
    revoke_all_grants_by(pid);
    unsafe {
        PROC_TABLE[index] = None;
        if let Some(region) = fixed {
            region.scrub();
        }
    }
    crate::ipc::owner_exited(pid);
    free_pid(index);
}

pub fn endpoint_has_handles(endpoint_id: u32) -> bool {
    (0..MAX_PROCS).any(|index| unsafe {
        PROC_TABLE[index].as_ref().is_some_and(|process| {
            process.handle_table.handles.iter().flatten().any(|handle| {
                handle.endpoint_id == endpoint_id
            })
        })
    })
}

pub fn proc_get(pid: u32) -> Option<&'static Process> {
    (0..MAX_PROCS).find_map(|index| unsafe {
        PROC_TABLE[index].as_ref().filter(|process| process.pid == pid)
    })
}

pub fn proc_get_mut(pid: u32) -> Option<&'static mut Process> {
    for index in 0..MAX_PROCS {
        let matches = unsafe { PROC_TABLE[index].as_ref().is_some_and(|process| process.pid == pid) };
        if matches { return unsafe { PROC_TABLE[index].as_mut() }; }
    }
    None
}

pub fn proc_count() -> usize {
    PROCS.iter().filter(|p| p.load(core::sync::atomic::Ordering::SeqCst) != 0).count()
}
/// Escolhe prximo processo Runnable/Ready (round-robin simples).
pub fn schedule_next(after_pid: u32) -> Option<u32> {
    let start = (0..MAX_PROCS)
        .find(|&index| unsafe { PROC_TABLE[index].as_ref().is_some_and(|process| process.pid == after_pid) })
        .unwrap_or(MAX_PROCS - 1);
    for off in 1..=MAX_PROCS {
        let idx = (start + off) % MAX_PROCS;
        unsafe {
            if let Some(p) = PROC_TABLE[idx].as_ref() {
                if p.state == ProcState::Ready || p.state == ProcState::Running {
                    return Some(p.pid);
                }
            }
        }
    }
    None
}

pub fn proc_set_state(pid: u32, state: ProcState) {
    if let Some(p) = proc_get_mut(pid) {
        p.state = state;
        if state != ProcState::Blocked {
            p.wait_endpoint = None;
        }
    }
}

/// Put a running process to sleep until a message is available on an endpoint.
pub fn block_on_endpoint(pid: u32, endpoint_id: u32) -> bool {
    let Some(process) = proc_get_mut(pid) else { return false };
    if process.state != ProcState::Running || endpoint_id == 0 {
        return false;
    }
    process.wait_endpoint = Some(endpoint_id);
    process.state = ProcState::Blocked;
    true
}

/// Wake one receiver for a newly queued message. One send wakes one waiter.
pub fn wake_one_endpoint_waiter(endpoint_id: u32) -> bool {
    for index in 0..MAX_PROCS {
        let process = unsafe { PROC_TABLE[index].as_mut() };
        if let Some(process) = process {
            if process.state == ProcState::Blocked && process.wait_endpoint == Some(endpoint_id) {
                process.wait_endpoint = None;
                process.state = ProcState::Ready;
                return true;
            }
        }
    }
    false
}

/// Wake all receivers when their endpoint owner exits and the endpoint closes.
pub fn wake_endpoint_waiters(endpoint_id: u32) -> usize {
    let mut woken = 0;
    for index in 0..MAX_PROCS {
        let process = unsafe { PROC_TABLE[index].as_mut() };
        if let Some(process) = process {
            if process.state == ProcState::Blocked && process.wait_endpoint == Some(endpoint_id) {
                process.wait_endpoint = None;
                process.state = ProcState::Ready;
                woken += 1;
            }
        }
    }
    woken
}

#[cfg(test)]
mod wait_tests {
    use super::*;

    #[test]
    fn endpoint_waiters_block_and_wake_without_losing_wait_state() {
        let first = proc_create().expect("first waiter");
        let second = proc_create().expect("second waiter");
        let unrelated = proc_create().expect("unrelated process");
        proc_set_state(first, ProcState::Running);
        proc_set_state(second, ProcState::Running);
        proc_set_state(unrelated, ProcState::Running);

        assert!(block_on_endpoint(first, 41));
        assert!(block_on_endpoint(second, 41));
        assert!(block_on_endpoint(unrelated, 42));
        assert_eq!(proc_get(first).unwrap().state, ProcState::Blocked);
        assert_eq!(proc_get(first).unwrap().wait_endpoint, Some(41));
        assert!(schedule_next(unrelated).is_none());
        assert!(wake_one_endpoint_waiter(42));
        assert_eq!(proc_get(unrelated).unwrap().state, ProcState::Ready);

        assert!(wake_one_endpoint_waiter(41));
        assert_eq!(proc_get(first).unwrap().state, ProcState::Ready);
        assert_eq!(proc_get(second).unwrap().state, ProcState::Blocked);
        assert_eq!(wake_endpoint_waiters(41), 1);
        assert_eq!(proc_get(second).unwrap().state, ProcState::Ready);
        assert_eq!(proc_get(unrelated).unwrap().state, ProcState::Ready);

        proc_exit(first);
        proc_exit(second);
        proc_exit(unrelated);
    }
}

/// Retorna (endpoint_id, rights) se o handle pertence ao processo.
pub fn proc_handle_rights(pid: u32, handle_id: u32) -> Option<(u32, u8)> {
    let p = proc_get(pid)?;
    let h = p.handle_table.get(handle_id)?;
    Some((h.endpoint_id, h.rights))
}

/// Grant a strictly attenuated IPC handle to another live process.
/// Delegated handles cannot delegate or revoke, keeping revocation bounded to
/// one level and preventing an untracked descendant capability from surviving.
pub fn delegate_handle(caller_pid: u32, source_id: u32, target_pid: u32, rights: u8) -> Option<u32> {
    const TRANSFERABLE: u8 = HandleRight::Read as u8
        | HandleRight::Write as u8
        | HandleRight::Send as u8
        | HandleRight::Receive as u8;

    if caller_pid == target_pid || rights == 0 || rights & !TRANSFERABLE != 0 {
        return None;
    }
    let source = proc_get(caller_pid)?.handle_table.get(source_id).copied()?;
    if !has_right(source.rights, HandleRight::Delegate) || rights & !source.rights != 0 {
        return None;
    }
    let target = proc_get_mut(target_pid)?;
    let id = target.handle_table.add(Handle {
        id: 0,
        endpoint_id: source.endpoint_id,
        rights,
        owner_pid: target_pid,
    })?;
    let slot = target.handle_table.handles.iter().position(|handle| {
        handle.is_some_and(|handle| handle.id == id)
    })?;
    target.handle_table.grants[slot] = Some(GrantOrigin {
        grantor_pid: caller_pid,
        source_handle_id: source_id,
    });
    Some(id)
}

/// Revoke every direct grant issued from `source_id` by `caller_pid`.
pub fn revoke_delegated_handles(caller_pid: u32, source_id: u32) -> Option<usize> {
    let source = proc_get(caller_pid)?.handle_table.get(source_id).copied()?;
    if !has_right(source.rights, HandleRight::Revoke) {
        return None;
    }
    let mut removed = 0usize;
    for process in 0..MAX_PROCS {
        let Some(process) = (unsafe { PROC_TABLE[process].as_mut() }) else { continue };
        for index in 0..MAX_HANDLES_PER_PROCESS {
            let matches = process.handle_table.grants[index].is_some_and(|grant| {
                grant.grantor_pid == caller_pid && grant.source_handle_id == source_id
            });
            if matches {
                process.handle_table.handles[index] = None;
                process.handle_table.grants[index] = None;
                removed += 1;
            }
        }
    }
    crate::ipc::collect_orphans();
    Some(removed)
}

fn revoke_all_grants_by(grantor_pid: u32) {
    for process in 0..MAX_PROCS {
        let Some(process) = (unsafe { PROC_TABLE[process].as_mut() }) else { continue };
        for index in 0..MAX_HANDLES_PER_PROCESS {
            if process.handle_table.grants[index]
                .is_some_and(|grant| grant.grantor_pid == grantor_pid)
            {
                process.handle_table.handles[index] = None;
                process.handle_table.grants[index] = None;
            }
        }
    }
}

/// Cria o primeiro processo init em modo usuário.
pub fn create_init_process() -> Option<u32> {
    let pid = proc_create()?;
    let proc = proc_get_mut(pid)?;

    proc.state = ProcState::Ready;

    uart_write_str("RDK:PROC:INIT pid=");
    uart_write_hex(pid as usize);
    uart_write_str("\r\n");

    Some(pid)
}
