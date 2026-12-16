//! Bounded M-mode PLIC routing for the discovered single-hart QEMU profile.

use core::ptr;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

const MAX_SOURCE: u32 = 97;
const MAX_VIRTIO: usize = 8;
const ENABLE_OFFSET: usize = 0x2000;
const CONTEXT_0_OFFSET: usize = 0x20_0000;

static PLIC_BASE: AtomicUsize = AtomicUsize::new(0);
static PLIC_SOURCE_LIMIT: AtomicU32 = AtomicU32::new(0);
static VIRTIO_BASES: [AtomicUsize; MAX_VIRTIO] = [const { AtomicUsize::new(0) }; MAX_VIRTIO];
static VIRTIO_SOURCES: [AtomicU32; MAX_VIRTIO] = [const { AtomicU32::new(0) }; MAX_VIRTIO];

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

pub fn init(profile: crate::fdt::IrqProfile) {
    if profile.plic_size < CONTEXT_0_OFFSET + 8
        || profile
            .plic_base
            .checked_add(CONTEXT_0_OFFSET + 4)
            .is_none()
        || profile.virtio_count > MAX_VIRTIO
        || profile.max_source == 0
        || profile.max_source > MAX_SOURCE
        || profile.virtio[..profile.virtio_count]
            .iter()
            .flatten()
            .any(|device| device.source >= profile.max_source)
        || profile.virtio[..profile.virtio_count]
            .iter()
            .any(Option::is_none)
    {
        return;
    }
    for index in 0..MAX_VIRTIO {
        VIRTIO_BASES[index].store(0, Ordering::Relaxed);
        VIRTIO_SOURCES[index].store(0, Ordering::Relaxed);
    }
    for (index, device) in profile.virtio[..profile.virtio_count]
        .iter()
        .flatten()
        .enumerate()
    {
        VIRTIO_BASES[index].store(device.base, Ordering::Relaxed);
        VIRTIO_SOURCES[index].store(device.source, Ordering::Relaxed);
    }
    PLIC_BASE.store(profile.plic_base, Ordering::Release);
    PLIC_SOURCE_LIMIT.store(profile.max_source, Ordering::Release);
    let base = profile.plic_base;
    let context = base + CONTEXT_0_OFFSET;
    write32(context, 0);
    for word in 0..3 {
        write32(base + ENABLE_OFFSET + word * 4, 0);
    }
    for device in profile.virtio[..profile.virtio_count].iter().flatten() {
        write32(base + device.source as usize * 4, 1);
        let mask = 1u32 << (device.source % 32);
        let word = base + ENABLE_OFFSET + (device.source as usize / 32) * 4;
        write32(word, read32(word) | mask);
    }
    unsafe { core::arch::asm!("fence iorw, iorw", options(nostack)) };
}

pub fn claim() -> u32 {
    let base = PLIC_BASE.load(Ordering::Acquire);
    if base == 0 {
        return 0;
    }
    read32(base + CONTEXT_0_OFFSET + 4)
}

pub fn enable_virtio_mmio(base: usize) -> Option<u32> {
    VIRTIO_BASES
        .iter()
        .zip(VIRTIO_SOURCES.iter())
        .find_map(|(known_base, source)| {
            (known_base.load(Ordering::Acquire) == base && base != 0)
                .then(|| source.load(Ordering::Relaxed))
                .filter(|source| *source != 0)
        })
}

pub fn complete(source: u32) {
    let base = PLIC_BASE.load(Ordering::Acquire);
    let source_limit = PLIC_SOURCE_LIMIT.load(Ordering::Acquire);
    if base == 0 || source == 0 || source >= source_limit {
        return;
    }
    write32(base + CONTEXT_0_OFFSET + 4, source);
    unsafe { core::arch::asm!("fence iorw, iorw", options(nostack)) };
}

/// Clear the VirtIO-MMIO interrupt status for a source known to be a virtio slot.
/// DMA used-ring validation remains in the driver's deferred completion path.
pub fn acknowledge_virtio(source: u32) -> bool {
    let base = VIRTIO_BASES
        .iter()
        .zip(VIRTIO_SOURCES.iter())
        .find_map(|(base, known_source)| {
            (known_source.load(Ordering::Acquire) == source && source != 0)
                .then(|| base.load(Ordering::Relaxed))
        });
    let Some(base) = base else {
        return false;
    };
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
