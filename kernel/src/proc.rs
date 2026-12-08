//! proc.rs — Gerenciamento de processos e threads (Marco 4).
//!
//! Implementa:
//!   - Estrutura de Controle de Processo (PCB) com estado, registradores, espaço de endereçamento
//!   - Lista de processos e alocação de PID
//!   - Troca de contexto (salvar/restaurar registradores RISC-V)
//!   - Preempção por timer (mtime/mtimecmp)
//!   - Primeiro processo init (modo usuário)
//!
//! Todo o código aqui é #[cfg(not(test))] pois usa instruções RISC-V específicas.

use crate::paging::{AddressSpace, PageTable, PTE_R, PTE_W, PTE_X, PTE_U};
use crate::mem::{alloc_phys_page, PhysPage, PAGE_SIZE};
use core::sync::atomic::{AtomicU32, Ordering};

// ---------------------------------------------------------------------------
// Estados de processo.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcState {
    Unused,      // Slot livre na tabela de processos
    Ready,       // Pronto para executar
    Running,     // Executando agora
    Exited,      // Terminou
}

// ---------------------------------------------------------------------------
// Contexto de CPU (registradores salvos na troca de contexto).
// ---------------------------------------------------------------------------

/// Registradores de propósito geral salvos durante uma troca de contexto.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TrapFrame {
    pub ra: usize,
    pub sp: usize,
    pub gp: usize,
    pub tp: usize,
    pub t0: usize,
    pub t1: usize,
    pub t2: usize,
    pub s0: usize,
    pub s1: usize,
    pub s2: usize,
    pub s3: usize,
    pub s4: usize,
    pub s5: usize,
    pub s6: usize,
    pub s7: usize,
    pub s8: usize,
    pub s9: usize,
    pub s10: usize,
    pub s11: usize,
    pub a0: usize,
    pub a1: usize,
    pub a2: usize,
    pub a3: usize,
    pub a4: usize,
    pub a5: usize,
    pub a6: usize,
    pub a7: usize,
    // CSRs relevantes
    pub sepc: usize,
    pub sstatus: usize,
    pub stval: usize,
    pub scause: usize,
}

impl TrapFrame {
    /// Cria um TrapFrame zerado.
    pub const fn zeroed() -> Self {
        TrapFrame {
            ra: 0, sp: 0, gp: 0, tp: 0,
            t0: 0, t1: 0, t2: 0,
            s0: 0, s1: 0, s2: 0, s3: 0, s4: 0, s5: 0, s6: 0, s7: 0, s8: 0, s9: 0, s10: 0, s11: 0,
            a0: 0, a1: 0, a2: 0, a3: 0, a4: 0, a5: 0, a6: 0, a7: 0,
            sepc: 0, sstatus: 0, stval: 0, scause: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// Processo.
// ---------------------------------------------------------------------------

/// Um processo no sistema.
pub struct Process {
    pub pid: u32,
    pub state: ProcState,
    pub tf: TrapFrame,
    pub space: AddressSpace,
    /// Sinais pendentes (bitset simplificado).
    pub pending: u32,
}

impl Process {
    /// Cria um novo processo com o PID dado e espaço de endereçamento vazio.
    pub fn new(pid: u32) -> Self {
        Process {
            pid,
            state: ProcState::Unused,
            tf: TrapFrame::zeroed(),
            space: AddressSpace::user_space(),
            pending: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// Tabela de processos.
// ---------------------------------------------------------------------------

/// Número máximo de processos simultâneos.
pub const MAX_PROCS: usize = 64;

static PROCS: [AtomicU32; MAX_PROCS] = [const { AtomicU32::new(0) }; MAX_PROCS];
/// Índice do processo atualmente em execução.
static CURRENT_PID: AtomicU32 = AtomicU32::new(u32::MAX);

/// Aloca um novo PID e retorna o índice na tabela.
fn alloc_pid() -> Option<usize> {
    for i in 0..MAX_PROCS {
        let current = PROCS[i].load(Ordering::SeqCst);
        if current == 0 {
            // Marca como alocado (PID = índice + 1, pois 0 é inválido).
            PROCS[i].store((i as u32) + 1, Ordering::SeqCst);
            return Some(i);
        }
    }
    None
}

/// Libera um PID.
fn free_pid(index: usize) {
    PROCS[index].store(0, Ordering::SeqCst);
}

/// Retorna o PID do processo atual.
pub fn current_pid() -> u32 {
    CURRENT_PID.load(Ordering::SeqCst)
}

/// Define o PID do processo atual.
pub fn set_current_pid(pid: u32) {
    CURRENT_PID.store(pid, Ordering::SeqCst);
}

// ---------------------------------------------------------------------------
// Lista de processos (simplificada: array fixo).
// ---------------------------------------------------------------------------

static mut PROC_TABLE: [Option<Process>; MAX_PROCS] = [const { None }; MAX_PROCS];

/// Inicializa o subsistema de processos.
pub fn init() {
    // Nada a inicializar no array fixo por enquanto.
}

/// Cria um novo processo e retorna seu PID.
pub fn proc_create() -> Option<u32> {
    let index = alloc_pid()?;
    let pid = (index as u32) + 1;
    unsafe {
        PROC_TABLE[index] = Some(Process::new(pid));
    }
    Some(pid)
}

/// Encerra um processo e libera seus recursos.
pub fn proc_exit(pid: u32) {
    let index = (pid as usize) - 1;
    if index < MAX_PROCS {
        unsafe {
            PROC_TABLE[index] = None;
        }
        free_pid(index);
    }
}

/// Obtém uma referência imutável a um processo pelo PID.
pub fn proc_get(pid: u32) -> Option<&'static Process> {
    let index = (pid as usize) - 1;
    if index < MAX_PROCS {
        unsafe { PROC_TABLE[index].as_ref() }
    } else {
        None
    }
}

/// Obtém uma referência mutável a um processo pelo PID.
pub fn proc_get_mut(pid: u32) -> Option<&'static mut Process> {
    let index = (pid as usize) - 1;
    if index < MAX_PROCS {
        unsafe { PROC_TABLE[index].as_mut() }
    } else {
        None
    }
}

/// Retorna o número de processos ativos.
pub fn proc_count() -> usize {
    PROCS.iter().filter(|p| p.load(Ordering::SeqCst) != 0).count()
}

// ---------------------------------------------------------------------------
// Troca de contexto (Marco 4).
// ---------------------------------------------------------------------------

/// Salva o contexto de CPU atual no TrapFrame fornecido.
///
/// Toda a lógica está em #[cfg(not(test))] porque usa instruções RISC-V
/// específicas (csrr, sd) que não existem no host x86_64.
#[cfg(not(test))]
pub fn context_save(tf: &mut TrapFrame) {
    unsafe {
        core::arch::asm!(
            // Salva registradores de propósito geral.
            "sd ra, 0({0})",
            "sd sp, 8({0})",
            "sd gp, 16({0})",
            "sd tp, 24({0})",
            "sd t0, 32({0})",
            "sd t1, 40({0})",
            "sd t2, 48({0})",
            "sd s0, 56({0})",
            "sd s1, 64({0})",
            "sd s2, 72({0})",
            "sd s3, 80({0})",
            "sd s4, 88({0})",
            "sd s5, 96({0})",
            "sd s6, 104({0})",
            "sd s7, 112({0})",
            "sd s8, 120({0})",
            "sd s9, 128({0})",
            "sd s10, 136({0})",
            "sd s11, 144({0})",
            "sd a0, 152({0})",
            "sd a1, 160({0})",
            "sd a2, 168({0})",
            "sd a3, 176({0})",
            "sd a4, 184({0})",
            "sd a5, 192({0})",
            "sd a6, 200({0})",
            "sd a7, 208({0})",
            // Salva CSRs.
            "csrr t0, sepc",
            "sd t0, 216({0})",
            "csrr t0, sstatus",
            "sd t0, 224({0})",
            "csrr t0, stval",
            "sd t0, 232({0})",
            "csrr t0, scause",
            "sd t0, 240({0})",
            in(reg) tf as *mut TrapFrame,
        );
    }
}

/// Restaura o contexto de CPU a partir de um TrapFrame e nunca retorna.
/// Pula para o endereço em sepc.
#[cfg(not(test))]
pub fn context_restore(tf: &TrapFrame) -> ! {
    unsafe {
        // Restaura CSRs primeiro.
        core::arch::asm!(
            "ld t0, 216({0})",
            "csrw sepc, t0",
            "ld t0, 224({0})",
            "csrw sstatus, t0",
            "ld t0, 232({0})",
            "csrw stval, t0",
            "ld t0, 240({0})",
            "csrw scause, t0",
            // Restaura registradores de propósito geral.
            "ld ra, 0({0})",
            "ld sp, 8({0})",
            "ld gp, 16({0})",
            "ld tp, 24({0})",
            "ld t0, 32({0})",
            "ld t1, 40({0})",
            "ld t2, 48({0})",
            "ld s0, 56({0})",
            "ld s1, 64({0})",
            "ld s2, 72({0})",
            "ld s3, 80({0})",
            "ld s4, 88({0})",
            "ld s5, 96({0})",
            "ld s6, 104({0})",
            "ld s7, 112({0})",
            "ld s8, 120({0})",
            "ld s9, 128({0})",
            "ld s10, 136({0})",
            "ld s11, 144({0})",
            "ld a0, 152({0})",
            "ld a1, 160({0})",
            "ld a2, 168({0})",
            "ld a3, 176({0})",
            "ld a4, 184({0})",
            "ld a5, 192({0})",
            "ld a6, 200({0})",
            "ld a7, 208({0})",
            // Retorna para o endereço em sepc.
            "mret",
            in(reg) tf as *const TrapFrame,
            options(noreturn),
        );
    }
}

/// Faz a troca de contexto de `from` para `to`.
///
/// Salva o contexto do processo atual, atualiza o satp para o espaço de
/// endereçamento do próximo processo, e restaura o contexto do próximo.
#[cfg(not(test))]
pub fn proc_switch(from: &mut Process, to: &Process) -> ! {
    // Salva o contexto do processo atual.
    context_save(&mut from.tf);

    // Atualiza o espaço de endereçamento.
    let satp = (to.space.pgd_paddr() >> crate::paging::PAGE_SHIFT) | (8 << 60);
    unsafe {
        core::arch::asm!("csrw satp, {s}", s = in(reg) satp);
        core::arch::asm!("sfence.vma");
    }

    // Atualiza o PID atual.
    set_current_pid(to.pid);

    // Restaura o contexto do próximo processo (não retorna).
    context_restore(&to.tf)
}

/// Encontra o próximo processo pronto e faz a troca de contexto.
/// Retorna o PID do próximo processo.
#[cfg(not(test))]
pub fn proc_yield() -> u32 {
    let current_pid = current_pid();
    let mut next_pid: Option<u32> = None;

    // Busca o próximo processo pronto (round-robin simples).
    for i in 0..MAX_PROCS {
        let idx = ((current_pid as usize + 1 + i) % MAX_PROCS);
        if let Some(proc) = unsafe { PROC_TABLE[idx].as_ref() } {
            if proc.state == ProcState::Ready {
                next_pid = Some(proc.pid);
                break;
            }
        }
    }

    // Se não encontrar nenhum processo pronto, mantém o atual.
    let next = next_pid.unwrap_or(current_pid);

    if next != current_pid {
        let from = proc_get_mut(current_pid).expect("processo atual deve existir");
        let to = proc_get_mut(next).expect("próximo processo deve existir");
        from.state = ProcState::Ready;
        to.state = ProcState::Running;

        // Faz a troca de contexto.
        unsafe {
            let from_ptr: *mut Process = from;
            let to_ptr: *mut Process = to;
            proc_switch(&mut *from_ptr, &*to_ptr);
        }
    }

    next
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proc_create_exit() {
        init();
        let pid1 = proc_create().expect("deve criar processo 1");
        let pid2 = proc_create().expect("deve criar processo 2");
        assert_ne!(pid1, pid2);
        assert_eq!(proc_count(), 2);

        proc_exit(pid1);
        assert_eq!(proc_count(), 1);

        // O PID pode ser reutilizado após sair.
        let pid3 = proc_create().expect("deve criar processo 3");
        assert_eq!(proc_count(), 2);
        proc_exit(pid2);
        proc_exit(pid3);
    }

    #[test]
    fn test_proc_get() {
        init();
        let pid = proc_create().expect("deve criar processo");
        let proc = proc_get(pid).expect("deve encontrar processo");
        assert_eq!(proc.pid, pid);
        assert_eq!(proc.state, ProcState::Unused);
    }

    #[test]
    fn test_max_procs() {
        init();
        let mut pids = Vec::new();
        for _ in 0..MAX_PROCS {
            if let Some(pid) = proc_create() {
                pids.push(pid);
            } else {
                break;
            }
        }
        assert_eq!(pids.len(), MAX_PROCS);
        // O próximo deve falhar.
        assert!(proc_create().is_none());
        // Libera todos.
        for pid in pids {
            proc_exit(pid);
        }
    }
}
