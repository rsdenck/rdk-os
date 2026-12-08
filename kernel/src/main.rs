//! main.rs — núcleo do rdk-kernel (Rust no_std), Marco 3+4: Memória, Isolamento e Processos.
//!
//! Entrada: `_start` definido via `global_asm!` configura stack, mtvec e chama
//! `rust_main`. O QEMU -kernel começa a executar em 0x80200000.
//!
//! Marco 3: inicializa memória física (bump allocator).
//! Marco 4: inicializa o subsistema de processos, cria o primeiro processo init
//! em modo usuário e faz a troca de contexto.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

use core::arch::global_asm;
use core::panic::PanicInfo;

mod uart;
mod mem;
mod paging;
use uart::{uart_write_str, uart_write_line, uart_write_hex};
use mem::init as mem_init;

// ============================================================================
// Marco 4: Gerenciamento de processos e troca de contexto.
// ============================================================================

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
    pub space: paging::AddressSpace,
    pub pending: u32,
}

impl Process {
    pub fn new(pid: u32) -> Self {
        Process {
            pid,
            state: ProcState::Unused,
            tf: TrapFrame::zeroed(),
            space: paging::AddressSpace::user_space(),
            pending: 0,
        }
    }
}

/// Número máximo de processos simultâneos.
pub const MAX_PROCS: usize = 64;

static PROCS: [core::sync::atomic::AtomicU32; MAX_PROCS] =
    [const { core::sync::atomic::AtomicU32::new(0) }; MAX_PROCS];
static CURRENT_PID: core::sync::atomic::AtomicU32 =
    core::sync::atomic::AtomicU32::new(u32::MAX);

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
    CURRENT_PID.load(core::sync::atomic::Ordering::SeqCst)
}

pub fn set_current_pid(pid: u32) {
    CURRENT_PID.store(pid, core::sync::atomic::Ordering::SeqCst);
}

static mut PROC_TABLE: [Option<Process>; MAX_PROCS] = [const { None }; MAX_PROCS];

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

// ---------------------------------------------------------------------------
// Primeiro processo init (modo usuário) - Marco 4.
// ---------------------------------------------------------------------------

/// Programa init embutido (código RISC-V):
///   loop: addi t0, t0, 1   ; incrementa contador
///         j   loop         ; repete para sempre
const INIT_CODE: [u8; 8] = [
    0x93, 0x10, 0x00, 0x00, // addi t0, t0, 1
    0xef, 0xf0, 0xff, 0xff, // j   loop
];

const USER_STACK_PAGES: usize = 2;

pub fn create_init_process() -> Option<u32> {
    let pid = proc_create()?;
    let proc = proc_get_mut(pid)?;

    let code_page = mem::alloc_phys_page().expect("sem memória para código init");
    let code_paddr = code_page.0;

    let code_vaddr = code_paddr as *mut u8;
    unsafe {
        for (i, &byte) in INIT_CODE.iter().enumerate() {
            code_vaddr.add(i).write_volatile(byte);
        }
    }

    let stack_pages: [mem::PhysPage; USER_STACK_PAGES] = [
        mem::alloc_phys_page().expect("sem memória para stack usuário"),
        mem::alloc_phys_page().expect("sem memória para stack usuário"),
    ];
    let stack_top = (stack_pages.last().unwrap().0 + mem::PAGE_SIZE) & !7;

    proc.space.map(code_paddr, code_paddr, paging::PTE_R | paging::PTE_X);

    for &page in &stack_pages {
        proc.space.map(page.0, page.0, paging::PTE_R | paging::PTE_W);
    }

    proc.tf.sepc = code_paddr;
    proc.tf.sp = stack_top;
    proc.tf.sstatus = 0;
    proc.tf.a0 = pid as usize;

    proc.state = ProcState::Ready;

    uart_write_str("RDK:PROC:INIT pid=");
    uart_write_hex(pid as usize);
    uart_write_str(" sp=");
    uart_write_hex(stack_top);
    uart_write_str(" pc=");
    uart_write_hex(code_paddr);
    uart_write_str("\r\n");

    Some(pid)
}

// ---------------------------------------------------------------------------
// Troca de contexto (Marco 4).
// ---------------------------------------------------------------------------

/// Salva o contexto de CPU atual no TrapFrame.
#[cfg(not(test))]
pub fn context_save(tf: &mut TrapFrame) {
    unsafe {
        core::arch::asm!(
            "sd ra, 0({0})", "sd sp, 8({0})", "sd gp, 16({0})", "sd tp, 24({0})",
            "sd t0, 32({0})", "sd t1, 40({0})", "sd t2, 48({0})",
            "sd s0, 56({0})", "sd s1, 64({0})", "sd s2, 72({0})",
            "sd s3, 80({0})", "sd s4, 88({0})", "sd s5, 96({0})",
            "sd s6, 104({0})", "sd s7, 112({0})", "sd s8, 120({0})",
            "sd s9, 128({0})", "sd s10, 136({0})", "sd s11, 144({0})",
            "sd a0, 152({0})", "sd a1, 160({0})", "sd a2, 168({0})",
            "sd a3, 176({0})", "sd a4, 184({0})", "sd a5, 192({0})",
            "sd a6, 200({0})", "sd a7, 208({0})",
            "csrr t0, sepc", "sd t0, 216({0})",
            "csrr t0, sstatus", "sd t0, 224({0})",
            "csrr t0, stval", "sd t0, 232({0})",
            "csrr t0, scause", "sd t0, 240({0})",
            in(reg) tf as *mut TrapFrame,
        );
    }
}

/// Restaura o contexto de CPU a partir de um TrapFrame e nunca retorna.
#[cfg(not(test))]
pub fn context_restore(tf: &TrapFrame) -> ! {
    unsafe {
        core::arch::asm!(
            "ld t0, 216({0})", "csrw sepc, t0",
            "ld t0, 224({0})", "csrw sstatus, t0",
            "ld t0, 232({0})", "csrw stval, t0",
            "ld t0, 240({0})", "csrw scause, t0",
            "ld ra, 0({0})", "ld sp, 8({0})", "ld gp, 16({0})", "ld tp, 24({0})",
            "ld t0, 32({0})", "ld t1, 40({0})", "ld t2, 48({0})",
            "ld s0, 56({0})", "ld s1, 64({0})", "ld s2, 72({0})",
            "ld s3, 80({0})", "ld s4, 88({0})", "ld s5, 96({0})",
            "ld s6, 104({0})", "ld s7, 112({0})", "ld s8, 120({0})",
            "ld s9, 128({0})", "ld s10, 136({0})", "ld s11, 144({0})",
            "ld a0, 152({0})", "ld a1, 160({0})", "ld a2, 168({0})",
            "ld a3, 176({0})", "ld a4, 184({0})", "ld a5, 192({0})",
            "ld a6, 200({0})", "ld a7, 208({0})",
            "mret",
            in(reg) tf as *const TrapFrame,
            options(noreturn),
        );
    }
}

/// Faz a troca de contexto de `from` para `to` (não retorna).
#[cfg(not(test))]
pub fn proc_switch(from: &mut Process, to: &Process) -> ! {
    context_save(&mut from.tf);
    let satp = (to.space.pgd_paddr() >> paging::PAGE_SHIFT) | (8 << 60);
    unsafe {
        core::arch::asm!("csrw satp, {s}", s = in(reg) satp);
        core::arch::asm!("sfence.vma");
    }
    set_current_pid(to.pid);
    context_restore(&to.tf)
}

/// Encontra o próximo processo pronto e faz a troca de contexto.
#[cfg(not(test))]
pub fn proc_yield() -> u32 {
    let current_pid = current_pid();
    let mut next_pid: Option<u32> = None;

    // Busca o próximo processo pronto (round-robin simples).
    for i in 0..MAX_PROCS {
        let idx = (current_pid as usize + 1 + i) % MAX_PROCS;
        if let Some(proc) = unsafe { PROC_TABLE[idx].as_ref() } {
            if proc.state == ProcState::Ready {
                next_pid = Some(proc.pid);
                break;
            }
        }
    }

    let next = next_pid.unwrap_or(current_pid);

    if next != current_pid {
        // Salva o contexto do processo atual (se houver um).
        if current_pid != u32::MAX {
            let from = proc_get_mut(current_pid).expect("processo atual deve existir");
            from.state = ProcState::Ready;
        }
        let to = proc_get_mut(next).expect("próximo processo deve existir");
        to.state = ProcState::Running;

        // Faz a troca de contexto.
        unsafe {
            if current_pid != u32::MAX {
                let from_ptr: *mut Process = proc_get_mut(current_pid).unwrap();
                let to_ptr: *mut Process = to;
                proc_switch(&mut *from_ptr, &*to_ptr);
            } else {
                // Primeiro processo: não há contexto para salvar.
                // Configura satp e salta diretamente para o próximo.
                let satp = (to.space.pgd_paddr() >> paging::PAGE_SHIFT) | (8 << 60);
                core::arch::asm!("csrw satp, {s}", s = in(reg) satp);
                core::arch::asm!("sfence.vma");
                set_current_pid(to.pid);
                context_restore(&to.tf);
            }
        }
        // proc_switch nunca retorna. Se retornar, algo deu errado.
        loop { unsafe { core::arch::asm!("wfi"); } }
    }
    next
}

// ============================================================================
// Entrada do kernel.
// ============================================================================

#[cfg(not(test))]
global_asm!(
    ".pushsection .text.init",
    ".global _start",
    "_start:",
    "    la sp, _initial_stack_space",
    "    li t0, 8192",
    "    add sp, sp, t0",
    "    csrwi mstatus, 0",
    "    la t1, trap_handler",
    "    csrw mtvec, t1",
    "    call rust_main",
    "1:",
    "    wfi",
    "    j 1b",
    ".popsection",
);

// Stack inicial (8 KiB) alocada no BSS.
#[no_mangle]
#[link_section = ".bss"]
#[used]
static mut _initial_stack_space: [u8; 8192] = [0; 8192];

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_main() -> ! {
    // Inicialização mínima para entrar no Rust no_std.

    // Marco 3: inicializa memória física (bump allocator).
    mem_init();

    // Marco 4: inicializa o subsistema de processos e cria o primeiro
    // processo init em modo usuário.
    init();
    if let Some(pid) = create_init_process() {
        uart_write_str("RDK:PROC:created pid=");
        uart_write_hex(pid as usize);
        uart_write_str("\r\n");
        // Faz a troca de contexto para o processo init (não retorna).
        proc_yield();
    }

    uart_write_line("RDK:MEM:OK");

    // Autoteste de boot.
    selftest();

    // Sucesso somente após autotestes.
    uart_write_line("RDK:BOOT:OK");

    loop { unsafe { core::arch::asm!("wfi"); } }
}

#[cfg(not(test))]
fn selftest() {
    uart_write_str("RDK:SELFTEST:START\r\n");

    let bss_ref = &raw mut _initial_stack_space as *mut u8 as usize;

    let first_byte = unsafe { (bss_ref as *const u8).read_volatile() };
    if first_byte != 0 {
        uart_write_line("RDK:BOOT:SELFTEST_FAIL:BSS_NOT_ZEROED");
        loop { unsafe { core::arch::asm!("wfi"); } }
    }
    uart_write_str("RDK:SELFTEST:BSS_OK\r\n");

    unsafe { (bss_ref as *mut u8).write_volatile(0xA5); }
    let verify = unsafe { (bss_ref as *const u8).read_volatile() };
    if verify != 0xA5 {
        uart_write_line("RDK:BOOT:SELFTEST_FAIL:MUTABLE_DATA");
        loop { unsafe { core::arch::asm!("wfi"); } }
    }
    unsafe { (bss_ref as *mut u8).write_volatile(0x00); }
    let verify2 = unsafe { (bss_ref as *const u8).read_volatile() };
    if verify2 != 0x00 {
        uart_write_line("RDK:BOOT:SELFTEST_FAIL:MUTABLE_DATA_ZERO");
        loop { unsafe { core::arch::asm!("wfi"); } }
    }
    uart_write_str("RDK:SELFTEST:MUTABLE_DATA_OK\r\n");

    uart_write_str("RDK:SELFTEST:DONE\r\n");
}

#[cfg(not(test))]
#[no_mangle]
#[link_section = ".text.trap"]
pub unsafe extern "C" fn trap_handler() -> ! {
    loop { unsafe { core::arch::asm!("wfi"); } }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    uart_write_line("RDK:BOOT:PANIC");
    loop { unsafe { core::arch::asm!("wfi"); } }
}

#[cfg(test)]
fn main() {}
