//! Physical user regions on the single-hart M-mode kernel.

pub const REGION_SIZE: usize = 64 * 1024;
pub const IMAGE_SIZE: usize = crate::mem::PAGE_SIZE;
const STACK_SIZE: usize = 16 * 1024;

#[derive(Clone, Copy)]
pub struct UserRegion {
    base: usize,
}

impl UserRegion {
    pub const fn new(base: usize) -> Self {
        assert!(base % REGION_SIZE == 0);
        Self { base }
    }

    fn image_end(self) -> usize {
        self.base + IMAGE_SIZE
    }

    fn stack_start(self) -> usize {
        self.stack_top() - STACK_SIZE
    }

    pub fn stack_top(self) -> usize {
        self.base + REGION_SIZE
    }

    pub fn readable(self, addr: usize, len: usize) -> bool {
        addr >= self.base
            && addr
                .checked_add(len)
                .is_some_and(|end| end <= self.image_end())
            || self.writable(addr, len)
    }

    pub fn writable(self, addr: usize, len: usize) -> bool {
        addr >= self.stack_start()
            && addr
                .checked_add(len)
                .is_some_and(|end| end <= self.stack_top())
    }

    /// Zero a slot that the kernel has taken away from its previous owner.
    ///
    /// The caller must own the entire physical slot and run in M-mode.
    pub unsafe fn scrub(self) {
        unsafe { core::ptr::write_bytes(self.base as *mut u8, 0, REGION_SIZE) };
    }

    /// Set TOR bounds with RX image, inaccessible gap and RW stack.
    pub fn activate(self) {
        const TOR: usize = 1 << 3;
        const READ: usize = 1;
        const WRITE: usize = 2;
        const EXECUTE: usize = 4;
        let config = ((TOR | READ | EXECUTE) << 8) | ((TOR | READ | WRITE) << 24);
        unsafe {
            core::arch::asm!(
                "csrw pmpcfg0, zero",
                "csrw pmpaddr0, {image_start}",
                "csrw pmpaddr1, {image_end}",
                "csrw pmpaddr2, {stack_start}",
                "csrw pmpaddr3, {stack_end}",
                "csrw pmpcfg0, {config}",
                image_start = in(reg) self.base >> 2,
                image_end = in(reg) self.image_end() >> 2,
                stack_start = in(reg) self.stack_start() >> 2,
                stack_end = in(reg) self.stack_top() >> 2,
                config = in(reg) config,
                options(nostack)
            );
        }
    }
}
