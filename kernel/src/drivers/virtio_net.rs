//! VirtIO 1.x MMIO Ethernet for the QEMU RV64 virt machine.

use core::{arch::asm, ptr};
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::time::Instant;

const MAX_QUEUE_SIZE: usize = 128;
const MIN_QUEUE_SIZE: usize = 8;
const MTU: usize = 1514;
const HEADER: usize = 12;
const PACKET_SIZE: usize = HEADER + MTU;
const MMIO_START: usize = 0x1000_1000;
const MMIO_STRIDE: usize = 0x1000;
const MMIO_SLOTS: usize = 8;
const VIRTIO_MAGIC: u32 = 0x7472_6976;
const FEATURE_MAC: u32 = 1 << 5;
const FEATURE_VERSION_1: u32 = 1;
const STATUS: usize = 0x70;
const ACK_DRIVER: u32 = 3;
const FEATURES_OK: u32 = 8;
const DRIVER_OK: u32 = 4;
const FAILED: u32 = 128;
const DEVICE_WRITE: u16 = 2;

#[repr(C, align(16))]
struct Descriptor {
    address: u64,
    len: u32,
    flags: u16,
    next: u16,
}

#[repr(C)]
struct Available {
    flags: u16,
    index: u16,
    entries: [u16; MAX_QUEUE_SIZE],
    used_event: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Completion {
    id: u32,
    len: u32,
}

#[repr(C)]
struct Used {
    flags: u16,
    index: u16,
    entries: [Completion; MAX_QUEUE_SIZE],
    avail_event: u16,
}

#[repr(C)]
struct Queue {
    descriptors: [Descriptor; MAX_QUEUE_SIZE],
    available: Available,
    used: Used,
    packets: [[u8; PACKET_SIZE]; MAX_QUEUE_SIZE],
}

// The sole hart owns both queues. DMA addresses are physical in M-mode.
// Shared ring fields are accessed with volatile operations and DMA fences.
static mut RX_QUEUE: Queue = unsafe { core::mem::zeroed() };
static mut TX_QUEUE: Queue = unsafe { core::mem::zeroed() };
static mut IRQ_SOURCE: Option<u32> = None;

#[inline]
fn dma_fence() {
    unsafe { asm!("fence iorw, iorw", options(nostack, preserves_flags)) };
}

#[derive(Clone, Copy)]
struct Registers(usize);

impl Registers {
    fn read(self, offset: usize) -> u32 {
        unsafe { ptr::read_volatile((self.0 + offset) as *const u32) }
    }

    fn write(self, offset: usize, value: u32) {
        unsafe { ptr::write_volatile((self.0 + offset) as *mut u32, value) }
    }

    fn address(self, offset: usize, address: usize) {
        self.write(offset, address as u32);
        self.write(offset + 4, (address >> 32) as u32);
    }

    fn notify(self, queue: u32) {
        dma_fence();
        self.write(0x50, queue);
    }
}

struct Ring {
    queue: *mut Queue,
    size: usize,
    submitted: u16,
    completed: u16,
    tx_in_flight: [bool; MAX_QUEUE_SIZE],
}

impl Ring {
    unsafe fn setup(regs: Registers, index: u32, queue: *mut Queue) -> Option<Self> {
        regs.write(0x30, index);
        let device_max = regs.read(0x34) as usize;
        if device_max < MIN_QUEUE_SIZE || regs.read(0x44) != 0 {
            return None;
        }
        let size = (MIN_QUEUE_SIZE..=MAX_QUEUE_SIZE)
            .rev()
            .find(|size| size.is_power_of_two() && *size <= device_max)?;

        ptr::addr_of_mut!((*queue).available.flags).write_volatile(0);
        regs.write(0x38, size as u32);
        regs.address(0x80, ptr::addr_of!((*queue).descriptors) as usize);
        regs.address(0x90, ptr::addr_of!((*queue).available) as usize);
        regs.address(0xa0, ptr::addr_of!((*queue).used) as usize);
        dma_fence();
        regs.write(0x44, 1);
        Some(Self {
            queue,
            size,
            submitted: 0,
            completed: 0,
            tx_in_flight: [false; MAX_QUEUE_SIZE],
        })
    }

    fn packet(&self, slot: usize) -> *mut u8 {
        unsafe { ptr::addr_of_mut!((*self.queue).packets[slot]).cast() }
    }

    fn submit(&mut self, slot: usize, len: usize, flags: u16) {
        unsafe {
            ptr::addr_of_mut!((*self.queue).descriptors[slot]).write_volatile(Descriptor {
                address: self.packet(slot) as u64,
                len: len as u32,
                flags,
                next: 0,
            });
            let entry = self.submitted as usize % self.size;
            ptr::addr_of_mut!((*self.queue).available.entries[entry]).write_volatile(slot as u16);
            dma_fence();
            self.submitted = self.submitted.wrapping_add(1);
            ptr::addr_of_mut!((*self.queue).available.index).write_volatile(self.submitted);
        }
    }

    fn complete(&mut self) -> Option<Completion> {
        unsafe {
            let used = ptr::addr_of!((*self.queue).used);
            if ptr::addr_of!((*used).index).read_volatile() == self.completed {
                return None;
            }
            dma_fence();
            let entry = self.completed as usize % self.size;
            let result = ptr::addr_of!((*used).entries[entry]).read_volatile();
            self.completed = self.completed.wrapping_add(1);
            Some(result)
        }
    }
}

pub struct Ethernet {
    regs: Registers,
    rx: Ring,
    tx: Ring,
    pub mac: [u8; 6],
}

impl Ethernet {
    // Called once from the scheduler's final idle path on hart zero.
    pub fn probe() -> Option<Self> {
        let regs = (0..MMIO_SLOTS)
            .map(|slot| Registers(MMIO_START + slot * MMIO_STRIDE))
            .find(|regs| regs.read(0) == VIRTIO_MAGIC && regs.read(4) == 2 && regs.read(8) == 1)?;

        regs.write(STATUS, 0);
        if regs.read(STATUS) != 0 {
            return None;
        }
        regs.write(STATUS, ACK_DRIVER);
        regs.write(0x14, 0);
        let low = regs.read(0x10);
        regs.write(0x14, 1);
        let high = regs.read(0x10);
        if low & FEATURE_MAC == 0 || high & FEATURE_VERSION_1 == 0 {
            regs.write(STATUS, ACK_DRIVER | FAILED);
            return None;
        }

        regs.write(0x24, 0);
        regs.write(0x20, FEATURE_MAC);
        regs.write(0x24, 1);
        regs.write(0x20, FEATURE_VERSION_1);
        regs.write(STATUS, ACK_DRIVER | FEATURES_OK);
        if regs.read(STATUS) & FEATURES_OK == 0 {
            regs.write(STATUS, ACK_DRIVER | FAILED);
            return None;
        }

        let queues = unsafe {
            Ring::setup(regs, 0, &raw mut RX_QUEUE).zip(Ring::setup(regs, 1, &raw mut TX_QUEUE))
        };
        let Some((mut rx, tx)) = queues else {
            regs.write(STATUS, ACK_DRIVER | FEATURES_OK | FAILED);
            return None;
        };
        let mut mac = [0; 6];
        for (offset, byte) in mac.iter_mut().enumerate() {
            *byte = unsafe { ptr::read_volatile((regs.0 + 0x100 + offset) as *const u8) };
        }

        for slot in 0..rx.size {
            rx.submit(slot, PACKET_SIZE, DEVICE_WRITE);
        }
        regs.write(STATUS, ACK_DRIVER | FEATURES_OK | DRIVER_OK);
        regs.notify(0);
        unsafe { IRQ_SOURCE = crate::plic::enable_virtio_mmio(regs.0); }
        Some(Self { regs, rx, tx, mac })
    }

    pub fn irq_source() -> Option<u32> {
        unsafe { IRQ_SOURCE }
    }

    fn reserve_tx_slot(&mut self) -> Option<usize> {
        while let Some(completion) = self.tx.complete() {
            crate::net::note_driver_tx_complete();
            let slot = completion.id as usize;
            if slot >= self.tx.size || !self.tx.tx_in_flight[slot] {
                return None;
            }
            self.tx.tx_in_flight[slot] = false;
        }
        let Some(slot) = (0..self.tx.size).find(|&slot| !self.tx.tx_in_flight[slot]) else {
            crate::net::note_driver_tx_no_slot();
            return None;
        };
        self.tx.tx_in_flight[slot] = true;
        Some(slot)
    }

    fn cancel_tx_reservation(&mut self, slot: usize) {
        if slot < self.tx.size {
            self.tx.tx_in_flight[slot] = false;
        }
    }
}

pub struct Receive<'a> {
    ring: &'a mut Ring,
    regs: Registers,
    slot: usize,
    len: usize,
}

impl RxToken for Receive<'_> {
    fn consume<R, F>(self, read: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        let data = unsafe {
            core::slice::from_raw_parts(self.ring.packet(self.slot).add(HEADER), self.len)
        };
        read(data)
    }
}

impl Drop for Receive<'_> {
    fn drop(&mut self) {
        self.ring.submit(self.slot, PACKET_SIZE, DEVICE_WRITE);
        self.regs.notify(0);
    }
}

pub struct Transmit<'a> {
    ring: &'a mut Ring,
    regs: Registers,
    slot: usize,
    submitted: bool,
}

impl TxToken for Transmit<'_> {
    fn consume<R, F>(mut self, len: usize, write: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        assert!(len <= MTU, "VirtIO frame exceeds Ethernet MTU");
        let packet = self.ring.packet(self.slot);
        let data = unsafe {
            ptr::write_bytes(packet, 0, HEADER);
            core::slice::from_raw_parts_mut(packet.add(HEADER), len)
        };
        let result = write(data);
        self.ring.submit(self.slot, HEADER + len, 0);
        crate::net::note_driver_tx_submit();
        self.submitted = true;
        self.regs.notify(1);
        result
    }
}

impl Drop for Transmit<'_> {
    fn drop(&mut self) {
        if !self.submitted {
            self.ring.tx_in_flight[self.slot] = false;
        }
    }
}

impl Device for Ethernet {
    type RxToken<'a> = Receive<'a>;
    type TxToken<'a> = Transmit<'a>;

    fn receive(&mut self, _: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        let tx_slot = self.reserve_tx_slot()?;
        let Some(used) = self.rx.complete() else {
            self.cancel_tx_reservation(tx_slot);
            return None;
        };
        crate::net::note_driver_rx();
        let slot = used.id as usize;
        if slot >= self.rx.size {
            self.cancel_tx_reservation(tx_slot);
            return None;
        }
        let len = used.len as usize;
        if !(HEADER + 14..=PACKET_SIZE).contains(&len) {
            crate::net::note_driver_rx_invalid();
            self.rx.submit(slot, PACKET_SIZE, DEVICE_WRITE);
            self.regs.notify(0);
            self.cancel_tx_reservation(tx_slot);
            return None;
        }
        Some((
            Receive {
                ring: &mut self.rx,
                regs: self.regs,
                slot,
                len: len - HEADER,
            },
            Transmit {
                ring: &mut self.tx,
                regs: self.regs,
                slot: tx_slot,
                submitted: false,
            },
        ))
    }

    fn transmit(&mut self, _: Instant) -> Option<Self::TxToken<'_>> {
        let slot = self.reserve_tx_slot()?;
        Some(Transmit {
            ring: &mut self.tx,
            regs: self.regs,
            slot,
            submitted: false,
        })
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ethernet;
        caps.max_transmission_unit = MTU;
        caps.max_burst_size = Some(self.tx.size);
        caps
    }
}
