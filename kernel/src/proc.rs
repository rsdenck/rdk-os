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
    pub user_region: Option<crate::user_mem::UserRegion>,
    pub handle_table: HandleTable,
}

impl Process {
    pub fn new(pid: u32) -> Self {
        Process {
            pid,
            state: ProcState::Unused,
            tf: TrapFrame::zeroed(),
            pending: 0,
            user_region: None,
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
    next_id: u32,
}

impl HandleTable {
    pub fn new() -> Self {
        HandleTable {
            handles: [None; MAX_HANDLES_PER_PROCESS],
            next_id: 1,
        }
    }

    pub fn add(&mut self, handle: Handle) -> Option<u32> {
        for i in 0..MAX_HANDLES_PER_PROCESS {
            if self.handles[i].is_none() {
                self.handles[i] = Some(handle);
                self.handles[i].as_mut().unwrap().id = self.next_id;
                self.next_id += 1;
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
                return self.handles[i].take();
            }
        }
        None
    }

    pub fn clear(&mut self) {
        for i in 0..MAX_HANDLES_PER_PROCESS {
            self.handles[i] = None;
        }
        self.next_id = 1;
    }
}

/// Número máximo de processos simultâneos.
pub const MAX_PROCS: usize = 64;

/// Contador atômico para alocação de PID.
static PROCS: [core::sync::atomic::AtomicU32; MAX_PROCS] =
    [const { core::sync::atomic::AtomicU32::new(0) }; MAX_PROCS];

fn alloc_pid() -> Option<usize> {
    for i in 0..MAX_PROCS {
        if PROCS[i].load(core::sync::atomic::Ordering::SeqCst) == 0 {
            PROCS[i].store((i as u32) + 1, core::sync::atomic::Ordering::SeqCst);
            return Some(i);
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
    let index = alloc_pid()?;
    let pid = (index as u32) + 1;
    unsafe {
        PROC_TABLE[index] = Some(Process::new(pid));
    }
    Some(pid)
}

/// Release a process on the scheduler hart after its final transition to M-mode.
pub fn proc_exit(pid: u32) {
    let Some(index) = (pid as usize).checked_sub(1).filter(|&index| index < MAX_PROCS) else {
        return;
    };

    // Copy the region out before removing the process and its handles.
    let Some(region) = (unsafe { PROC_TABLE[index].as_ref().map(|process| process.user_region) }) else {
        return;
    };
    unsafe {
        PROC_TABLE[index] = None;
        if let Some(region) = region {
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
    let index = (pid as usize).checked_sub(1)?;
    if index < MAX_PROCS {
        unsafe { PROC_TABLE[index].as_ref() }
    } else {
        None
    }
}

pub fn proc_get_mut(pid: u32) -> Option<&'static mut Process> {
    let index = (pid as usize).checked_sub(1)?;
    if index < MAX_PROCS {
        unsafe { PROC_TABLE[index].as_mut() }
    } else {
        None
    }
}

pub fn proc_count() -> usize {
    PROCS.iter().filter(|p| p.load(core::sync::atomic::Ordering::SeqCst) != 0).count()
}
/// Escolhe prximo processo Runnable/Ready (round-robin simples).
pub fn schedule_next(after_pid: u32) -> Option<u32> {
    let start = if after_pid == 0 || after_pid as usize > MAX_PROCS { 0 } else { after_pid as usize };
    for off in 1..=MAX_PROCS {
        let idx = (start + off - 1) % MAX_PROCS;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState { Running, Exited, Crashed, Restarting }

/// Tabela de servicos supervisionados (máx 16).
static SERVICE_TABLE: [core::sync::atomic::AtomicU32; 16] = [const { core::sync::atomic::AtomicU32::new(0) }; 16];

/// Inscreve um serviço (PID) sob supervisão do init.
pub fn service_register(pid: u32) {
    let idx = (pid as usize - 1) % 16;
    unsafe { SERVICE_TABLE[idx].store(pid, core::sync::atomic::Ordering::SeqCst); }
}

/// Registra que o serviço exited; o init deve chamar service_mark_exited(pid) após proc_exit.
pub fn service_mark_exited(pid: u32) {
    let idx = (pid as usize - 1) % 16;
    unsafe { SERVICE_TABLE[idx].store(0, core::sync::atomic::Ordering::SeqCst); }
}

/// O init chama isto para tentar reiniciar um serviço que saiu.
pub fn service_try_restart(pid: u32) -> Option<u32> {
    let idx = (pid as usize - 1) % 16;
    unsafe {
        let prev = SERVICE_TABLE[idx].load(core::sync::atomic::Ordering::SeqCst);
        if prev == 0 { return None; } // não estava inscrito
        // Marca como Restarting para evitar loop imediato se ainda está vivo
        SERVICE_TABLE[idx].store(0, core::sync::atomic::Ordering::SeqCst);
        // Aqui criaria um novo processo; por enquanto apenas retornamos o pid original
        Some(pid)
    }
}
pub fn proc_set_state(pid: u32, state: ProcState) {
    if let Some(p) = proc_get_mut(pid) { p.state = state; }
}

/// Retorna (endpoint_id, rights) se o handle pertence ao processo.
pub fn proc_handle_rights(pid: u32, handle_id: u32) -> Option<(u32, u8)> {
    let p = proc_get(pid)?;
    let h = p.handle_table.get(handle_id)?;
    Some((h.endpoint_id, h.rights))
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