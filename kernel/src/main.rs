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
mod proc;
mod ipc;
use uart::{uart_write_str, uart_write_line, uart_write_hex};
use mem::init as mem_init;
use proc::{init as proc_init};

// Declara e implementa funções de contexto via global_asm!.
#[cfg(not(test))]
global_asm!(
    ".pushsection .text",
    ".globl context_save",
    ".type context_save, @function",
    "context_save:",
    "sd ra, 0(a0)",
    "sd sp, 8(a0)",
    "sd gp, 16(a0)",
    "sd tp, 24(a0)",
    "sd t0, 32(a0)",
    "sd t1, 40(a0)",
    "sd t2, 48(a0)",
    "sd s0, 56(a0)",
    "sd s1, 64(a0)",
    "sd s2, 72(a0)",
    "sd s3, 80(a0)",
    "sd s4, 88(a0)",
    "sd s5, 96(a0)",
    "sd s6, 104(a0)",
    "sd s7, 112(a0)",
    "sd s8, 120(a0)",
    "sd s9, 128(a0)",
    "sd s10, 136(a0)",
    "sd s11, 144(a0)",
    "sd a0, 152(a0)",
    "sd a1, 160(a0)",
    "sd a2, 168(a0)",
    "sd a3, 176(a0)",
    "sd a4, 184(a0)",
    "sd a5, 192(a0)",
    "sd a6, 200(a0)",
    "sd a7, 208(a0)",
    "csrr t0, sepc",
    "sd t0, 216(a0)",
    "csrr t0, sstatus",
    "sd t0, 224(a0)",
    "csrr t0, stval",
    "sd t0, 232(a0)",
    "csrr t0, scause",
    "sd t0, 240(a0)",
    "ret",
    ".globl context_restore",
    ".type context_restore, @function",
    "context_restore:",
    "ld t0, 216(a0)",
    "csrw sepc, t0",
    "ld t0, 224(a0)",
    "csrw sstatus, t0",
    "ld t0, 232(a0)",
    "csrw stval, t0",
    "ld t0, 240(a0)",
    "csrw scause, t0",
    "ld ra, 0(a0)",
    "ld sp, 8(a0)",
    "ld gp, 16(a0)",
    "ld tp, 24(a0)",
    "ld t0, 32(a0)",
    "ld t1, 40(a0)",
    "ld t2, 48(a0)",
    "ld s0, 56(a0)",
    "ld s1, 64(a0)",
    "ld s2, 72(a0)",
    "ld s3, 80(a0)",
    "sd s5, 96(a0)",
    "sd s6, 104(a0)",
    "sd s7, 112(a0)",
    "sd s8, 120(a0)",
    "sd s9, 128(a0)",
    "sd s10, 136(a0)",
    "sd s11, 144(a0)",
    "ld a0, 152(a0)",
    "ld a1, 160(a0)",
    "ld a2, 168(a0)",
    "ld a3, 176(a0)",
    "ld a4, 184(a0)",
    "ld a5, 192(a0)",
    "ld a6, 200(a0)",
    "ld a7, 208(a0)",
    "li t0, 0x80000000",
    "csrw mtvec, t0",
    "mret",
);

// Declara as funções implementadas via global_asm!.
extern "C" {
    fn context_save(tf: *mut proc::TrapFrame);
    fn context_restore(tf: *const proc::TrapFrame) -> !;
}

/// Faz a troca de contexto para o próximo processo pronto.
///! Variável global para o PID do processo atual.
static mut CURRENT_PID: u32 = u32::MAX;

pub fn current_pid() -> u32 {
    unsafe { CURRENT_PID }
}

pub fn set_current_pid(pid: u32) {
    unsafe { CURRENT_PID = pid; }
}

/// Configura o vetor de traps (mtvec) para o trap_handler.
pub fn set_mtvec(addr: usize) {
    unsafe {
        core::arch::asm!("csrw mtvec, {t}", t = in(reg) addr);
    }
}

/// Encontra o próximo processo pronto e faz a troca de contexto.
#[cfg(not(test))]
pub fn proc_yield() -> u32 {
    let current_pid = unsafe { CURRENT_PID };
    let mut next_pid: Option<u32> = None;

    // Busca o próximo processo pronto (round-robin simples).
    for i in 0..proc::MAX_PROCS {
        let idx = (current_pid as usize + 1 + i) % proc::MAX_PROCS;
        if let Some(proc) = unsafe { proc::PROC_TABLE[idx].as_ref() } {
            if proc.state == proc::ProcState::Ready {
                next_pid = Some(proc.pid);
                break;
            }
        }
    }

    let next = next_pid.unwrap_or(current_pid);

    if next != current_pid {
        let from = unsafe { proc::proc_get_mut(current_pid).expect("processo atual deve existir") };
        from.state = proc::ProcState::Ready;
        let to = unsafe { proc::proc_get_mut(next).expect("próximo processo deve existir") };
        to.state = proc::ProcState::Running;

        // Salva o contexto do processo atual e carrega o do próximo.
        unsafe {
            context_save(&mut from.tf);
            set_current_pid(to.pid);
            context_restore(&to.tf);
        }
        // context_restore nunca retorna. Se retornar, algo deu errado.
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

    // Marco 4: inicializa IPC.
    ipc::init();

    // Marco 4: inicializa subsistema de processos e cria init.
    proc_init();
    if let Some(pid) = proc::create_init_process() {
        uart_write_str("RDK:PROC:created pid=");
        uart_write_hex(pid as usize);
        uart_write_str("\r\n");
        // Faz a troca de contexto para o processo init.
        set_current_pid(pid);
        // Configura o vetor de traps para o trap_handler.
        set_mtvec(trap_handler as usize);
        uart_write_str("RDK:PROC:before_yield\r\n");
        proc_yield();
        uart_write_str("RDK:PROC:after_yield (NAO DEVERIA CHEGAR)\r\n");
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
    uart_write_line("RDK:BOOT:PANIC:trap_handler");
    loop { unsafe { core::arch::asm!("wfi"); } }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    uart_write_line("RDK:BOOT:PANIC:panic_handler");
    loop { unsafe { core::arch::asm!("wfi"); } }
}

#[cfg(test)]
fn main() {}