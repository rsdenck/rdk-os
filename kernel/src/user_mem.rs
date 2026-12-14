//! Physical user regions on the single-hart M-mode kernel.

pub const REGION_SIZE: usize = 64 * 1024;
pub const IMAGE_SIZE: usize = crate::mem::PAGE_SIZE;
const STACK_SIZE: usize = 16 * 1024;

#[derive(Clone, Copy)]
pub struct UserRegion {
    base: usize,
    heap_pages: usize,
}

impl UserRegion {
    pub const fn new(base: usize) -> Self {
        assert!(base % REGION_SIZE == 0);
        Self {
            base,
            heap_pages: 0,
        }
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

    pub fn heap_start(self) -> usize {
        self.base + 2 * crate::mem::PAGE_SIZE
    }
    pub fn heap_end(self) -> usize {
        self.heap_start() + self.heap_pages * crate::mem::PAGE_SIZE
    }
    pub const MAX_HEAP_PAGES: usize = (REGION_SIZE - STACK_SIZE) / crate::mem::PAGE_SIZE - 3;

    fn grown(self, pages: usize) -> Option<Self> {
        let total = self.heap_pages.checked_add(pages)?;
        if pages == 0 || total > Self::MAX_HEAP_PAGES {
            return None;
        }
        Some(Self {
            heap_pages: total,
            ..self
        })
    }
    /// Caller owns this process region and serializes with all execution on it.
    pub unsafe fn grow_heap(&mut self, pages: usize) -> Option<usize> {
        let next = self.grown(pages)?;
        let start = self.heap_end();
        core::ptr::write_bytes(start as *mut u8, 0, pages * crate::mem::PAGE_SIZE);
        *self = next;
        Some(start)
    }
    /// Release only the tail; ownership, single-hart and M-mode are required.
    pub unsafe fn shrink_heap(&mut self, pages: usize) -> bool {
        if pages == 0 || pages > self.heap_pages {
            return false;
        }
        let next = Self {
            heap_pages: self.heap_pages - pages,
            ..*self
        };
        core::ptr::write_bytes(next.heap_end() as *mut u8, 0, pages * crate::mem::PAGE_SIZE);
        *self = next;
        true
    }

    pub fn readable(self, addr: usize, len: usize) -> bool {
        addr >= self.base
            && addr
                .checked_add(len)
                .is_some_and(|end| end <= self.image_end())
            || self.writable(addr, len)
    }

    pub fn writable(self, addr: usize, len: usize) -> bool {
        (addr >= self.heap_start()
            && addr
                .checked_add(len)
                .is_some_and(|end| end <= self.heap_end()))
            || addr >= self.stack_start()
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
        let config = ((TOR | READ | EXECUTE) << 8)
            | ((TOR | READ | WRITE) << 24)
            | ((TOR | READ | WRITE) << 40);
        unsafe {
            core::arch::asm!(
                "csrw pmpcfg0, zero",
                "csrw pmpaddr0, {image_start}",
                "csrw pmpaddr1, {image_end}",
                "csrw pmpaddr2, {heap_start}",
                "csrw pmpaddr3, {heap_end}",
                "csrw pmpaddr4, {stack_start}",
                "csrw pmpaddr5, {stack_end}",
                "csrw pmpcfg0, {config}",
                image_start = in(reg) self.base >> 2,
                image_end = in(reg) self.image_end() >> 2,
                heap_start = in(reg) self.heap_start() >> 2,
                heap_end = in(reg) self.heap_end() >> 2,
                stack_start = in(reg) self.stack_start() >> 2,
                stack_end = in(reg) self.stack_top() >> 2,
                config = in(reg) config,
                options(nostack)
            );
        }
    }
}

#[cfg(test)]
mod heap_tests {
    use super::*;
    #[test]
    fn heap_boundaries_preserve_guard_and_stack() {
        let empty = UserRegion::new(0x8040_0000);
        assert!(!empty.writable(empty.heap_start(), 1));
        let full = empty.grown(UserRegion::MAX_HEAP_PAGES).unwrap();
        assert!(full.writable(full.heap_start(), full.heap_pages * crate::mem::PAGE_SIZE));
        assert!(!full.writable(full.heap_end(), 1));
        assert_eq!(full.stack_start() - full.heap_end(), crate::mem::PAGE_SIZE);
        assert!(!full.readable(full.heap_end() - 1, 2));
        assert!(!full.writable(usize::MAX - 1, 4));
    }
    #[test]
    fn oom_overflow_and_zero_do_not_change_geometry() {
        let region = UserRegion::new(0x8040_0000);
        for pages in [0, usize::MAX, UserRegion::MAX_HEAP_PAGES + 1] {
            assert!(region.grown(pages).is_none());
        }
        let one = region.grown(1).unwrap();
        assert!(one.grown(usize::MAX).is_none());
        assert_eq!(region.heap_end(), region.heap_start());
    }
}
