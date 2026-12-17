//! Modern VirtIO MMIO block discovery and bounded synchronous DMA transport.
//! Destructive I/O proof is restricted to the block-selftest build feature.
use crate::uart::{uart_write_hex, uart_write_line, uart_write_str};
use core::ptr;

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
        let capacity = read_capacity(base);
        match capacity {
            Some(sectors) if sectors > 0 => {
                uart_write_str("RDK:BLOCK:CAPACITY_SECTORS_HIGH=");
                uart_write_hex((sectors >> 32) as usize);
                uart_write_line("");
                uart_write_str("RDK:BLOCK:CAPACITY_SECTORS=");
                uart_write_hex(sectors as usize);
                uart_write_line("");
                uart_write_line("RDK:BLOCK:DISCOVERED");
                #[cfg(feature = "block-selftest")]
                io_proof(base, sectors);
                #[cfg(not(feature = "block-selftest"))]
                unsafe {
                    DEVICE = Block::init(base, sectors).ok();
                }
            }
            _ => uart_write_line("RDK:BLOCK:INVALID_CONFIG"),
        }
        return;
    }
    uart_write_line("RDK:BLOCK:ABSENT");
}

fn read_capacity(base: usize) -> Option<u64> {
    for _ in 0..8 {
        let generation = read(base, 0xfc);
        let low = read(base, 0x100);
        let high = read(base, 0x104);
        if generation == read(base, 0xfc) {
            let sectors = (u64::from(high) << 32) | u64::from(low);
            return (sectors > 0).then_some(sectors);
        }
    }
    None
}

// One outstanding request, one boot hart, identity-mapped physical DMA.
// Buffers remain static even after timeout, so a late device cannot DMA into
// reclaimed stack memory. A timeout permanently poisons this driver instance.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct Desc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}
#[repr(C)]
struct Avail {
    flags: u16,
    idx: u16,
    ring: [u16; 8],
    event: u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct UsedElem {
    id: u32,
    len: u32,
}
#[repr(C)]
struct Used {
    flags: u16,
    idx: u16,
    ring: [UsedElem; 8],
    event: u16,
}
#[repr(C)]
struct Header {
    kind: u32,
    reserved: u32,
    sector: u64,
}
#[repr(C)]
struct Dma {
    desc: [Desc; 8],
    avail: Avail,
    used: Used,
    header: Header,
    data: [u8; 512],
    status: u8,
}
static mut DMA: Dma = unsafe { core::mem::zeroed() };
fn fence() {
    unsafe { core::arch::asm!("fence iorw, iorw", options(nostack)) };
}
fn write(base: usize, off: usize, value: u32) {
    unsafe { ptr::write_volatile((base + off) as *mut u32, value) }
}
fn address(base: usize, off: usize, addr: usize) {
    write(base, off, addr as u32);
    write(base, off + 4, (addr >> 32) as u32);
}
fn ticks() -> u64 {
    unsafe { ptr::read_volatile(0x0200_bff8 as *const u64) }
}

#[derive(Debug, PartialEq, Clone, Copy)]
#[repr(u8)]
pub(crate) enum Error {
    Unsupported,
    ReadOnly,
    Bounds,
    Timeout,
    Device,
    InvalidCompletion,
    Busy,
}
struct Block {
    base: usize,
    capacity: u64,
    index: u16,
    readonly: bool,
    flush_supported: bool,
    failed: bool,
    active: Option<(u32, u64)>,
}
impl Block {
    // Called once, before interrupts are enabled. No reentrant DMA ownership.
    unsafe fn init(base: usize, capacity: u64) -> Result<Self, Error> {
        write(base, 0x70, 0);
        if read(base, 0x70) != 0 {
            return Err(Error::Device);
        }
        write(base, 0x70, 3);
        write(base, 0x14, 0);
        let low = read(base, 0x10);
        write(base, 0x14, 1);
        if read(base, 0x10) & 1 == 0 {
            return Err(Error::Unsupported);
        }
        write(base, 0x24, 0);
        write(base, 0x20, low & ((1 << 9) | (1 << 5)));
        write(base, 0x24, 1);
        write(base, 0x20, 1);
        write(base, 0x70, 11);
        if read(base, 0x70) & 8 == 0 {
            return Err(Error::Unsupported);
        }
        write(base, 0x30, 0);
        if read(base, 0x34) < 8 || read(base, 0x44) != 0 {
            return Err(Error::Unsupported);
        }
        let q = &raw mut DMA;
        ptr::write_bytes(q, 0, 1);
        // Isolated selftests poll completion and must not leave pending PLIC
        // events for later boot phases. The separate storage IRQ proof covers
        // the production interrupt path.
        let poll_only = cfg!(any(
            feature = "block-selftest",
            feature = "storage-recovery-selftest"
        ));
        (*q).avail.flags = if poll_only { 1 } else { 0 };
        write(base, 0x38, 8);
        address(base, 0x80, ptr::addr_of!((*q).desc) as usize);
        address(base, 0x90, ptr::addr_of!((*q).avail) as usize);
        address(base, 0xa0, ptr::addr_of!((*q).used) as usize);
        fence();
        write(base, 0x44, 1);
        write(base, 0x70, 15);
        if poll_only {
            IRQ_SOURCE = None;
        } else {
            IRQ_SOURCE = Some(crate::plic::enable_virtio_mmio(base).ok_or(Error::Unsupported)?);
        }
        Ok(Self {
            base,
            capacity,
            index: 0,
            readonly: low & (1 << 5) != 0,
            flush_supported: low & (1 << 9) != 0,
            failed: false,
            active: None,
        })
    }
    fn begin(&mut self, kind: u32, sector: u64, data: &mut [u8; 512]) -> Result<(), Error> {
        if self.active.is_some() {
            return Err(Error::Busy);
        }
        if self.failed {
            return Err(Error::Device);
        }
        if kind == 4 && !self.flush_supported {
            return Err(Error::Unsupported);
        }
        if kind != 4 {
            crate::block::Request::new(sector, 512, self.capacity).map_err(|_| Error::Bounds)?;
        }
        if kind == 1 && self.readonly {
            return Err(Error::ReadOnly);
        }
        unsafe {
            let q = &raw mut DMA;
            (*q).header = Header {
                kind,
                reserved: 0,
                sector,
            };
            (*q).status = 0xff;
            if kind == 1 {
                (*q).data.copy_from_slice(data);
            }
            (*q).desc[0] = Desc {
                addr: ptr::addr_of!((*q).header) as u64,
                len: 16,
                flags: 1,
                next: if kind == 4 { 2 } else { 1 },
            };
            (*q).desc[1] = Desc {
                addr: ptr::addr_of!((*q).data) as u64,
                len: 512,
                flags: if kind == 0 { 3 } else { 1 },
                next: 2,
            };
            (*q).desc[2] = Desc {
                addr: ptr::addr_of!((*q).status) as u64,
                len: 1,
                flags: 2,
                next: 0,
            };
            ptr::addr_of_mut!((*q).avail.ring[self.index as usize % 8]).write_volatile(0);
            fence();
            let expected = self.index.wrapping_add(1);
            ptr::addr_of_mut!((*q).avail.idx).write_volatile(expected);
            fence();
            write(self.base, 0x50, 0);
            #[cfg(feature = "storage-recovery-selftest")]
            {
                SUBMISSIONS += 1;
            }
            self.active = Some((kind, ticks()));
        }
        Ok(())
    }
    fn complete(&mut self, data: &mut [u8; 512]) -> Option<Result<(), Error>> {
        let (kind, started) = self.active?;
        #[cfg(any(feature = "storage-selftest", feature = "storage-recovery-selftest"))]
        unsafe {
            if FORCE_TIMEOUT {
                if ticks().wrapping_sub(started) <= 20_000_000 {
                    return None;
                }
                FORCE_TIMEOUT = false;
                self.active = None;
                self.failed = true;
                return Some(Err(Error::Timeout));
            }
        }
        if self.failed {
            self.active = None;
            return Some(Err(Error::Device));
        }
        unsafe {
            let q = &raw mut DMA;
            if ptr::addr_of!((*q).used.idx).read_volatile() == self.index {
                if ticks().wrapping_sub(started) <= 20_000_000 {
                    return None;
                }
                self.failed = true;
                self.active = None;
                write(self.base, 0x70, 143);
                return Some(Err(Error::Timeout));
            }
            fence();
            self.active = None;
            let mut used = ptr::addr_of!((*q).used.ring[self.index as usize % 8]).read_volatile();
            #[cfg(feature = "storage-recovery-selftest")]
            if FORCE_INVALID {
                used.id = u32::MAX;
                FORCE_INVALID = false;
            }
            #[cfg(feature = "storage-recovery-selftest")]
            if FORCE_INVALID_LEN {
                used.len = used.len.wrapping_add(1);
                FORCE_INVALID_LEN = false;
            }
            if ptr::addr_of!((*q).used.idx).read_volatile() != self.index.wrapping_add(1)
                || used.id != 0
                || used.len != if kind == 0 { 513 } else { 1 }
            {
                self.failed = true;
                write(self.base, 0x70, 143);
                return Some(Err(Error::InvalidCompletion));
            }
            self.index = self.index.wrapping_add(1);
            let status = ptr::addr_of!((*q).status).read_volatile();
            if status != 0 {
                #[cfg(feature = "block-selftest")]
                {
                    uart_write_str("RDK:BLOCK:DEVICE_STATUS kind=");
                    uart_write_hex(kind as usize);
                    uart_write_str(" value=");
                    uart_write_hex(status as usize);
                    uart_write_line("");
                }
                return Some(Err(Error::Device));
            }
            if kind == 0 {
                for (i, byte) in data.iter_mut().enumerate() {
                    *byte = ptr::addr_of!((*q).data[i]).read_volatile();
                }
            }
        }
        Some(Ok(()))
    }
    fn request(&mut self, kind: u32, sector: u64, data: &mut [u8; 512]) -> Result<(), Error> {
        self.begin(kind, sector, data)?;
        loop {
            if let Some(result) = self.complete(data) {
                return result;
            }
            core::hint::spin_loop();
        }
    }
}

#[cfg(feature = "block-selftest")]
fn io_proof(base: usize, capacity: u64) {
    let mut stage = 0usize;
    let result = (|| -> Result<(), Error> {
        stage = 1;
        let mut disk = unsafe { Block::init(base, capacity)? };
        let mut sector = [0u8; 512];
        stage = 2;
        disk.request(0, 0, &mut sector)?;
        // Only an explicitly provisioned disposable image may be modified.
        if &sector[..17] != b"RDK-BLOCK-TEST-v1" {
            return Err(Error::Unsupported);
        }
        stage = 3;
        if disk.request(0, capacity, &mut sector) != Err(Error::Bounds) {
            return Err(Error::Device);
        }
        uart_write_line("RDK:BLOCK:BOUNDS:OK");
        if !disk.flush_supported {
            if disk.request(4, 0, &mut sector) != Err(Error::Unsupported) {
                return Err(Error::Device);
            }
            uart_write_line("RDK:BLOCK:FLUSH:UNSUPPORTED:OK");
            return Ok(());
        }
        stage = 4;
        disk.request(0, 1, &mut sector)?;
        let pattern = core::array::from_fn::<_, 512, _>(|i| (i as u8).wrapping_mul(37));
        if sector == pattern {
            uart_write_line("RDK:BLOCK:PERSIST:OK");
            return Ok(());
        }
        if disk.readonly {
            if disk.request(1, 1, &mut sector) != Err(Error::ReadOnly) {
                return Err(Error::Device);
            }
            uart_write_line("RDK:BLOCK:READONLY:OK");
            return Ok(());
        }
        // Exercise ring reuse beyond queue capacity.
        for _ in 0..20 {
            sector = pattern;
            stage = 5;
            disk.request(1, 1, &mut sector)?;
            stage = 6;
            disk.request(4, 0, &mut sector)?;
            sector.fill(0);
            stage = 7;
            disk.request(0, 1, &mut sector)?;
            if sector != pattern {
                uart_write_str("RDK:BLOCK:PERSIST:MISMATCH offset=");
                uart_write_hex(sector.iter().zip(pattern.iter()).position(|(a, b)| a != b).unwrap_or(512));
                uart_write_line("");
                return Err(Error::Device);
            }
            stage = 4;
        }
        uart_write_line("RDK:BLOCK:WRITE:FLUSH:READ:OK");
        Ok(())
    })();
    if let Err(error) = result {
        uart_write_str("RDK:BLOCK:IO:STAGE=");
        uart_write_hex(stage);
        uart_write_line("");
        uart_write_str("RDK:BLOCK:ERROR=");
        uart_write_hex(error as usize);
        uart_write_line("");
        uart_write_line("RDK:BLOCK:IO:FAIL");
    }
}

// Accessed exclusively on the boot hart, with interrupts disabled in syscall traps.
static mut DEVICE: Option<Block> = None;
static mut IRQ_SOURCE: Option<u32> = None;

pub fn irq_source() -> Option<u32> {
    unsafe { IRQ_SOURCE }
}

#[cfg(feature = "storage-recovery-irq-selftest")]
pub fn enable_runtime_irq() -> bool {
    unsafe {
        let Some(device) = (&mut *(&raw mut DEVICE)).as_mut() else {
            return false;
        };
        let q = &raw mut DMA;
        ptr::addr_of_mut!((*q).avail.flags).write_volatile(0);
        fence();
        let Some(source) = crate::plic::enable_virtio_mmio(device.base) else {
            return false;
        };
        IRQ_SOURCE = Some(source);
        true
    }
}

pub fn read_sector(sector: u64, bytes: &mut [u8; 512]) -> Result<(), ()> {
    unsafe {
        let device = (&mut *(&raw mut DEVICE)).as_mut().ok_or(())?;
        device.request(0, sector, bytes).map_err(|_| ())
    }
}
pub fn capacity() -> Option<u64> {
    unsafe { (&*(&raw const DEVICE)).as_ref().map(|d| d.capacity) }
}

pub fn write_sector(sector: u64, bytes: &mut [u8; 512]) -> Result<(), ()> {
    unsafe {
        (&mut *(&raw mut DEVICE))
            .as_mut()
            .ok_or(())?
            .request(1, sector, bytes)
            .map_err(|_| ())
    }
}
pub fn flush() -> Result<(), ()> {
    unsafe {
        (&mut *(&raw mut DEVICE))
            .as_mut()
            .ok_or(())?
            .request(4, 0, &mut [0; 512])
            .map_err(|_| ())
    }
}

/// Nonblocking runtime submission; no waiting or borrowed DMA buffer survives.
pub fn begin(kind: u32, sector: u64, data: &mut [u8; 512]) -> Result<(), Error> {
    unsafe {
        (&mut *(&raw mut DEVICE))
            .as_mut()
            .ok_or(Error::Device)?
            .begin(kind, sector, data)
    }
}
pub fn complete(data: &mut [u8; 512]) -> Option<Result<(), Error>> {
    unsafe { (&mut *(&raw mut DEVICE)).as_mut()?.complete(data) }
}
/// Reset must be acknowledged before the shared DMA arena can be reused.
/// Never retry the failed write or flush; its outcome may be uncertain.
pub fn recover() -> bool {
    unsafe {
        let Some(device) = (&mut *(&raw mut DEVICE)).as_mut() else {
            return false;
        };
        #[cfg(feature = "storage-recovery-selftest")]
        if REFUSE_RESET {
            return false;
        }
        let base = device.base;
        write(base, 0x70, 0);
        fence();
        if read(base, 0x70) != 0 {
            return false;
        }
        let Some(capacity) = read_capacity(base) else {
            DEVICE = None;
            return false;
        };
        DEVICE = Block::init(base, capacity).ok();
        DEVICE.is_some()
    }
}

#[cfg(any(feature = "storage-selftest", feature = "storage-recovery-selftest"))]
static mut FORCE_TIMEOUT: bool = false;
#[cfg(any(feature = "storage-selftest", feature = "storage-recovery-selftest"))]
pub fn inject_failure() {
    unsafe {
        FORCE_TIMEOUT = true;
    }
}

#[cfg(feature = "storage-recovery-selftest")]
static mut REFUSE_RESET: bool = false;
#[cfg(feature = "storage-recovery-selftest")]
pub fn refuse_reset(value: bool) {
    unsafe {
        REFUSE_RESET = value;
    }
}
#[cfg(feature = "storage-recovery-selftest")]
pub fn submissions() -> u64 {
    unsafe { SUBMISSIONS }
}
#[cfg(feature = "storage-recovery-selftest")]
static mut SUBMISSIONS: u64 = 0;

#[cfg(feature = "storage-recovery-selftest")]
static mut FORCE_INVALID: bool = false;
#[cfg(feature = "storage-recovery-selftest")]
pub fn inject_invalid_completion() {
    unsafe {
        FORCE_INVALID = true;
    }
}
#[cfg(feature = "storage-recovery-selftest")]
static mut FORCE_INVALID_LEN: bool = false;
#[cfg(feature = "storage-recovery-selftest")]
pub fn inject_invalid_completion_len() {
    unsafe {
        FORCE_INVALID_LEN = true;
    }
}
