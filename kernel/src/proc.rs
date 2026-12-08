//! proc.rs — Gerenciamento de processos (Marco 4).
//! Estruturas de controle de processo (PCB) e alocação de PID.

use crate::uart::{uart_write_str, uart_write_hex};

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
    pub handle_table: HandleTable,
}

impl Process {
    pub fn new(pid: u32) -> Self {
        Process {
            pid,
            state: ProcState::Unused,
            tf: TrapFrame::zeroed(),
            pending: 0,
            handle_table: HandleTable::new(),
        }
    }
}

/// Um serviço em execução no sistema.
#[derive(Debug, Clone)]
pub struct Service {
    pub id: u32,
    pub name: [u8; 32],
    pub pid: u32,
    pub state: ServiceState,
    pub restart_count: u32,
    pub max_restarts: u32,
}

/// Estado de um serviço.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    Running,
    Stopped,
    Failed,
    Restarting,
    Exited,
}

impl Service {
    pub fn new(pid: u32, name: &str, max_restarts: u32) -> Self {
        let mut name_array = [0u8; 32];
        let name_bytes = name.as_bytes();
        let name_len = name_bytes.len().min(32);
        name_array[..name_len].copy_from_slice(&name_bytes[..name_len]);
        Service {
            id: 0,
            name: name_array,
            pid,
            state: ServiceState::Running,
            restart_count: 0,
            max_restarts,
        }
    }
}

/// Número máximo de serviços.
const MAX_SERVICES: usize = 32;

/// Registro global de serviços.
static mut SERVICES: [Option<Service>; MAX_SERVICES] = [const { None }; MAX_SERVICES];
static mut NEXT_SERVICE_ID: u32 = 1;

/// Registra um novo serviço.
pub fn register_service(pid: u32, name: &str, max_restarts: u32) -> Option<u32> {
    unsafe {
        for i in 0..MAX_SERVICES {
            if SERVICES[i].is_none() {
                let name_bytes = name.as_bytes();
                let name_len = name_bytes.len().min(32);
                let mut name_array = [0u8; 32];
                name_array[..name_len].copy_from_slice(&name_bytes[..name_len]);

                SERVICES[i] = Some(Service {
                    id: NEXT_SERVICE_ID,
                    name: name_array,
                    pid,
                    state: ServiceState::Running,
                    restart_count: 0,
                    max_restarts,
                });

                let id = NEXT_SERVICE_ID;
                NEXT_SERVICE_ID += 1;
                return Some(id);
            }
        }
        None
    }
}

/// Encontra um serviço por ID.
pub fn get_service(id: u32) -> Option<Service> {
    unsafe { SERVICES[id as usize % MAX_SERVICES].as_ref().map(|s| s.clone()) }
}

/// Encontra um serviço por PID.
pub fn find_service_by_pid(pid: u32) -> Option<Service> {
    unsafe {
        SERVICES.iter().find_map(|s| {
            if let Some(svc) = s {
                if svc.pid == pid {
                    Some(svc.clone())
                } else {
                    None
                }
            } else {
                None
            }
        })
    }
}

/// Reinicia um serviço falhado.
pub fn restart_service(pid: u32) -> Option<u32> {
    let svc = find_service_by_pid(pid)?;
    if svc.restart_count >= svc.max_restarts {
        return None; // Máximo de reinicializações atingido
    }

    // Marcar como reiniciando
    unsafe {
        for svc in SERVICES.iter_mut() {
            if let Some(s) = svc {
                if s.pid == pid {
                    s.state = ServiceState::Restarting;
                    s.restart_count += 1;
                    break;
                }
            }
        }
    }

    // Criar novo processo para o serviço
    let new_pid = proc_create()?;
    
    // Atualizar o serviço com o novo PID
    unsafe {
        for svc in SERVICES.iter_mut() {
            if let Some(s) = svc {
                if s.pid == pid {
                    s.pid = new_pid;
                    s.state = ServiceState::Running;
                    break;
                }
            }
        }
    }

    Some(new_pid)
}

/// Finaliza um serviço.
pub fn stop_service(pid: u32) -> bool {
    unsafe {
        for i in 0..MAX_SERVICES {
            if let Some(ref mut s) = SERVICES[i] {
                if s.pid == pid {
                    s.state = ServiceState::Exited;
                    return true;
                }
            }
        }
        false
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
pub const MAX_HANDLES_PER_PROCESS: usize = 64;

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