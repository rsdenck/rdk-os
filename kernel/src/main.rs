//! main.rs — núcleo do rdk-kernel (Rust no_std), Marco 3: Memória e Isolamento.
//!
//! Entrada: `_start` definido via `global_asm!` configura stack, mtvec e chama
//! `rust_main`. O QEMU -kernel começa a executar em 0x80200000.
//!
//! Marco 3: inicializa memória física (bump allocator) e prepara a base para
//! paginação Sv39 em marcos posteriores.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

use core::arch::global_asm;
use core::panic::PanicInfo;

mod uart;
mod mem;
mod paging;
mod proc;
use uart::{uart_write_str, uart_write_line};
use mem::{init as mem_init};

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
    // Reserva a memória usada pelo kernel (código, dados, BSS, stack).
    mem_init();

    uart_write_line("RDK:MEM:OK");

    // Autoteste de boot: confirma que o BSS está zerado e que um dado
    // mutável pode ser escrito e lido de volta.
    selftest();

    // Sucesso somente após autotestes.
    uart_write_line("RDK:BOOT:OK");

    loop { unsafe { core::arch::asm!("wfi"); } }
}

#[cfg(not(test))]
fn selftest() {
    uart_write_str("RDK:SELFTEST:START\r\n");

    // Referência a uma variável estática no .bss (endereço correto via &raw mut).
    let bss_ref = &raw mut _initial_stack_space as *mut u8 as usize;

    // Confirma que o BSS foi zerado.
    let first_byte = unsafe { (bss_ref as *const u8).read_volatile() };
    if first_byte != 0 {
        uart_write_line("RDK:BOOT:SELFTEST_FAIL:BSS_NOT_ZEROED");
        loop { unsafe { core::arch::asm!("wfi"); } }
    }
    uart_write_str("RDK:SELFTEST:BSS_OK\r\n");

    // Leitura/escrita de um dado mutável.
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
