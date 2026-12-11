//! Read-only discovery of modern VirtIO MMIO block devices.
//! Queue negotiation and data transfer are deliberately separate next steps.
use core::ptr;
use crate::uart::{uart_write_hex, uart_write_line, uart_write_str};

fn read(base: usize, offset: usize) -> u32 {
    unsafe { ptr::read_volatile((base + offset) as *const u32) }
}

pub fn probe() {
    for slot in 0..8 {
        let base = 0x1000_1000 + slot * 0x1000;
        if read(base, 0) != 0x7472_6976 || read(base, 8) != 2 {
            continue;
        }
        if read(base, 4) != 2 {
            uart_write_line("RDK:BLOCK:UNSUPPORTED_TRANSPORT");
            continue;
        }
        // ConfigGeneration protects split 64-bit capacity reads against changes.
        let mut capacity = None;
        for _ in 0..8 {
            let generation = read(base, 0xfc);
            let low = read(base, 0x100);
            let high = read(base, 0x104);
            if generation == read(base, 0xfc) {
                capacity = Some((u64::from(high) << 32) | u64::from(low));
                break;
            }
        }
        match capacity {
            Some(sectors) if sectors > 0 => {
                uart_write_str("RDK:BLOCK:CAPACITY_SECTORS_HIGH=");
                uart_write_hex((sectors >> 32) as usize);
                uart_write_line("");
                uart_write_str("RDK:BLOCK:CAPACITY_SECTORS=");
                uart_write_hex(sectors as usize);
                uart_write_line("");
                uart_write_line("RDK:BLOCK:DISCOVERED");
            }
            _ => uart_write_line("RDK:BLOCK:INVALID_CONFIG"),
        }
        return;
    }
    uart_write_line("RDK:BLOCK:ABSENT");
}
