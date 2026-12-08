//! uart.rs — driver da UART 16550 (Rust no_std).
//!
//! Acesso direto a MMIO da UART 16550 do QEMU virt (0x10000000).
//! Toda a lógica de MMIO fica isolada aqui, em blocos `unsafe`.
//!
//! Nota: este módulo está em Rust puro por enquanto. A infraestrutura de C
//! freestanding (build.rs, src/platform/uart.c) está preservada para quando o
//! toolchain cross C estiver devidamente configurado para emitir a tag de
//! hard-float ABI compatível com riscv64gc-unknown-none-elf.

/// Endereço base da UART 16550 no QEMU virt.
const UART_BASE: *mut u8 = 0x1000_0000 as *mut u8;

/// Offset do registrador THR (Transmitter Holding Register) — escrita.
const THR: usize = 0x00;
/// Offset do registrador LSR (Line Status Register) — leitura.
const LSR: usize = 0x05;
/// Bit 5 do LSR: THRE (Transmitter Holding Register Empty).
const LSR_THRE: u8 = 0x20;

/// Escreve um único byte na UART, aguardando o transmissor ficar pronto.
pub fn uart_write_byte(byte: u8) {
    unsafe {
        let lsr: *const u8 = UART_BASE.add(LSR);
        while (lsr.read_volatile() & LSR_THRE) == 0 {
            // Spin-wait. Sem interrupções neste marco.
        }
        let thr: *mut u8 = UART_BASE.add(THR);
        thr.write_volatile(byte);
    }
}

/// Escreve uma string de terminação nula na UART.
pub fn uart_write_str(s: &str) {
    for byte in s.bytes() {
        uart_write_byte(byte);
    }
}

/// Escreve uma string seguida de retorno de carro + nova linha.
pub fn uart_write_line(s: &str) {
    uart_write_str(s);
    uart_write_byte(b'\r');
    uart_write_byte(b'\n');
}

/// Escreve um número em hexadecimal na UART (8 dígitos).
pub fn uart_write_hex(val: usize) {
    const DIGITS: [u8; 16] = *b"0123456789abcdef";
    uart_write_byte(b'0');
    uart_write_byte(b'x');
    for i in (0..8).rev() {
        let nibble = ((val >> (i * 4)) & 0xf) as u8;
        uart_write_byte(DIGITS[nibble as usize]);
    }
}
