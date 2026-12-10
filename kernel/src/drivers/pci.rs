//! PCIe root-bus enumeration and BAR mapping for QEMU virt.

use core::{arch::asm, ptr};

const ECAM: usize = 0x3000_0000;
const BAR0: usize = 0x10;
const COMMAND: usize = 0x04;
const MEMORY_SPACE: u16 = 1 << 1;
const BUS_MASTER: u16 = 1 << 2;
const DEVICE_WINDOW_START: usize = 0x4000_0000;
const DEVICE_WINDOW_END: usize = 0x4010_0000;

#[derive(Clone, Copy)]
pub struct Function {
    config: usize,
}

impl Function {
    fn read(self, offset: usize) -> u32 {
        unsafe { ptr::read_volatile((self.config + offset) as *const u32) }
    }

    fn write(self, offset: usize, value: u32) {
        unsafe { ptr::write_volatile((self.config + offset) as *mut u32, value) };
    }

    fn command(self, value: u16) {
        // Use a halfword so the adjacent write-one-to-clear status stays intact.
        unsafe { ptr::write_volatile((self.config + COMMAND) as *mut u16, value) };
    }

    pub fn class(self) -> u32 {
        self.read(0x08) >> 8
    }

    pub fn map_bar0(self, window: &mut MmioWindow) -> Option<MappedBar> {
        let original = self.read(BAR0);
        let wide = match original & 0b111 {
            0 => false,
            4 => true,
            _ => return None,
        };
        let upper = if wide { self.read(BAR0 + 4) } else { 0 };
        let command = self.read(COMMAND) as u16;
        // This early-boot allocator maps unassigned devices before ownership.
        if original & !0xF != 0 || upper != 0 || command & (MEMORY_SPACE | BUS_MASTER) != 0 {
            return None;
        }

        self.write(BAR0, u32::MAX);
        if wide {
            self.write(BAR0 + 4, u32::MAX);
        }
        let low_mask = self.read(BAR0) & !0xF;
        let high_mask = if wide { self.read(BAR0 + 4) } else { u32::MAX };
        self.write(BAR0, original);
        if wide {
            self.write(BAR0 + 4, upper);
        }
        if low_mask == 0 {
            return None;
        }

        let mask = (u64::from(high_mask) << 32) | u64::from(low_mask);
        let size = (!mask).checked_add(1)? as usize;
        let address = window.allocate(size)?;
        self.write(BAR0, address as u32 | (original & 0xF));
        if wide {
            self.write(BAR0 + 4, (address >> 32) as u32);
        }
        self.command(command | MEMORY_SPACE);
        unsafe { asm!("fence iorw, iorw", options(nostack)) };
        Some(MappedBar { address, size })
    }
}

pub fn root_functions() -> impl Iterator<Item = Function> {
    (0..32).flat_map(|slot| {
        let config = ECAM + (slot << 15);
        let first = Function { config };
        let count = if first.read(0) as u16 == u16::MAX {
            0
        } else if first.read(0x0c) & (1 << 23) != 0 {
            8
        } else {
            1
        };
        (0..count)
            .map(move |index| Function {
                config: config + (index << 12),
            })
            .filter(|function| function.read(0) as u16 != u16::MAX)
    })
}

pub struct MmioWindow {
    next: usize,
}

impl MmioWindow {
    pub const fn new() -> Self {
        Self {
            next: DEVICE_WINDOW_START,
        }
    }

    fn allocate(&mut self, size: usize) -> Option<usize> {
        if !size.is_power_of_two() {
            return None;
        }
        let address = self.next.checked_add(size - 1)? & !(size - 1);
        let end = address.checked_add(size)?;
        if end > DEVICE_WINDOW_END {
            return None;
        }
        self.next = end;
        Some(address)
    }
}

pub struct MappedBar {
    address: usize,
    size: usize,
}

impl MappedBar {
    pub fn read32(&self, offset: usize) -> Option<u32> {
        if offset % 4 != 0 || offset.checked_add(4)? > self.size {
            return None;
        }
        Some(unsafe { ptr::read_volatile((self.address + offset) as *const u32) })
    }
}
