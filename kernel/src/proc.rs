//! proc.rs — Gerenciamento de processos (Marco 4).
//! Estruturas de controle de processo (PCB) e alocação de PID.

/// Estados de processo.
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
}

impl TrapFrame {
    pub const fn zeroed() -> Self {
        TrapFrame {
            ra: 0, sp: 0, gp: 0, tp: 0,
            t0: 0, t1: 0, t2: 0,
            s0: 0, s1: 0, s2: 0, s3: 0, s4: 0, s5: 0, s6: 0, s7: 0,
            s8: 0, s9: 0, s10: 0, s11: 0,
            a0: 0, a1: 0, a2: 0, a3: 0, a4: 0, a5: 0, a6: 0, a7: 0,
            sepc: 0, sstatus: 0, stval: 0, scause: 0,
        }
    }
}

/// Um processo no sistema.
pub struct Process {
    pub pid: u32,
    pub state: ProcState,
    pub tf: TrapFrame,
    pub pending: u32,
}

impl Process {
    pub fn new(pid: u32) -> Self {
        Process {
            pid,
            state: ProcState::Unused,
            tf: TrapFrame::zeroed(),
            pending: 0,
        }
    }
}

/// Número máximo de processos simultâneos.
pub const MAX_PROCS: usize = 64;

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

pub fn current_pid() -> u32 {
    static CURRENT_PID: core::sync::atomic::AtomicU32 =
        core::sync::atomic::AtomicU32::new(u32::MAX);
    CURRENT_PID.load(core::sync::atomic::Ordering::SeqCst)
}

pub fn set_current_pid(pid: u32) {
    static CURRENT_PID: core::sync::atomic::AtomicU32 =
        core::sync::atomic::AtomicU32::new(u32::MAX);
    CURRENT_PID.store(pid, core::sync::atomic::Ordering::SeqCst);
}

/// Tabela de processos (acesso público para o kernel).
///
/// Contém os processos do sistema, indexados por PID - 1.
pub static mut PROC_TABLE: [Option<Process>; MAX_PROCS] = [const { None }; MAX_PROCS];

pub fn init() {
    // Nada a inicializar.
}

pub fn proc_create() -> Option<u32> {
    let index = alloc_pid()?;
    let pid = (index as u32) + 1;
    unsafe {
        PROC_TABLE[index] = Some(Process::new(pid));
    }
    Some(pid)
}

pub fn proc_exit(pid: u32) {
    let index = (pid as usize) - 1;
    if index < MAX_PROCS {
        unsafe {
            PROC_TABLE[index] = None;
        }
        free_pid(index);
    }
}

pub fn proc_get(pid: u32) -> Option<&'static Process> {
    let index = (pid as usize) - 1;
    if index < MAX_PROCS {
        unsafe { PROC_TABLE[index].as_ref() }
    } else {
        None
    }
}

pub fn proc_get_mut(pid: u32) -> Option<&'static mut Process> {
    let index = (pid as usize) - 1;
    if index < MAX_PROCS {
        unsafe { PROC_TABLE[index].as_mut() }
    } else {
        None
    }
}

pub fn proc_count() -> usize {
    PROCS.iter().filter(|p| p.load(core::sync::atomic::Ordering::SeqCst) != 0).count()
}