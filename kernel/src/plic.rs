//! Minimal M-mode PLIC routing for the QEMU virt IRQ proof.
//!
//! The QEMU virt DTB places its PLIC at 0x0c000000. Context zero is hart 0
//! M-mode. VirtIO-MMIO slots use source IDs 1 through 8. Production discovery
//! must replace this fixed profile with the generated device tree.

use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};

const BASE: usize = 0x0c00_0000;
const ENABLE_CONTEXT_0: usize = BASE + 0x2000;
const CONTEXT_0: usize = BASE + 0x20_0000;
const THRESHOLD: usize = CONTEXT_0;
const CLAIM_COMPLETE: usize = CONTEXT_0 + 4;
const MAX_SOURCE: u32 = 96;

static CLAIM_COUNTS: [AtomicU32; MAX_SOURCE as usize] =
    [const { AtomicU32::new(0) }; MAX_SOURCE as usize];
static KERNEL_CLAIM_COUNTS: [AtomicU32; MAX_SOURCE as usize] =
    [const { AtomicU32::new(0) }; MAX_SOURCE as usize];

fn read32(address: usize) -> u32 {
    unsafe { ptr::read_volatile(address as *const u32) }
}

fn write32(address: usize, value: u32) {
    unsafe { ptr::write_volatile(address as *mut u32, value) }
}

pub fn init() {
    write32(THRESHOLD, 0);
    write32(ENABLE_CONTEXT_0, 0);
    unsafe { core::arch::asm!("fence iorw, iorw", options(nostack)) };
}

pub fn enable_virtio_mmio(base: usize) -> Option<u32> {
    let first = 0x1000_1000usize;
    let last = first + 7 * 0x1000;
    if !(first..=last).contains(&base) || (base - first) % 0x1000 != 0 {
        return None;
    }
    let source = ((base - first) / 0x1000 + 1) as u32;
    if source == 0 || source >= MAX_SOURCE {
        return None;
    }

    write32(BASE + source as usize * 4, 1);
    let mask = 1u32 << (source % 32);
    let word = ENABLE_CONTEXT_0 + (source as usize / 32) * 4;
    write32(word, read32(word) | mask);
    unsafe { core::arch::asm!("fence iorw, iorw", options(nostack)) };
    Some(source)
}

pub fn claim() -> u32 {
    read32(CLAIM_COMPLETE)
}

pub fn complete(source: u32) {
    write32(CLAIM_COMPLETE, source);
    unsafe { core::arch::asm!("fence iorw, iorw", options(nostack)) };
}

/// Clear the VirtIO-MMIO interrupt status for a source known to be a virtio slot.
/// DMA used-ring validation remains in the driver's deferred completion path.
pub fn acknowledge_virtio(source: u32) -> bool {
    if !(1..=8).contains(&source) {
        return false;
    }
    let base = 0x1000_1000 + (source as usize - 1) * 0x1000;
    let status = read32(base + 0x60);
    if status == 0 {
        return false;
    }
    write32(base + 0x64, status);
    unsafe { core::arch::asm!("fence iorw, iorw", options(nostack)) };
    true
}

pub fn record(source: u32, from_kernel: bool) {
    if (source as usize) < CLAIM_COUNTS.len() {
        CLAIM_COUNTS[source as usize].fetch_add(1, Ordering::Relaxed);
        if from_kernel {
            KERNEL_CLAIM_COUNTS[source as usize].fetch_add(1, Ordering::Relaxed);
        }
    }
}

pub fn kernel_count(source: u32) -> u32 {
    KERNEL_CLAIM_COUNTS
        .get(source as usize)
        .map_or(0, |count| count.load(Ordering::Relaxed))
}

pub fn count(source: u32) -> u32 {
    CLAIM_COUNTS
        .get(source as usize)
        .map_or(0, |count| count.load(Ordering::Relaxed))
}
