//! Physical user regions on the single-hart M-mode kernel.

pub const REGION_SIZE: usize = 64 * 1024;
pub const IMAGE_SIZE: usize = crate::mem::PAGE_SIZE;
const STACK_SIZE: usize = 16 * 1024;

#[derive(Clone, Copy)]
pub struct UserRegion {
    base: usize,
    heap_pages: usize,
    // End of each page-rounded RX, R and RW segment.
    ends: [usize; 3],
    rights: [usize; 3],
}

impl UserRegion {
    pub const fn new(base: usize) -> Self {
        assert!(base % REGION_SIZE == 0);
        Self {
            base,
            heap_pages: 0,
            ends: [base + IMAGE_SIZE; 3],
            rights: [5, 0, 0],
        }
    }

    /// The caller owns the entire aligned slot and must fence.i before dispatch.
    /// The source must be disjoint from the destination.
    pub unsafe fn load_elf(base: usize, image: &[u8]) -> Option<Self> {
        let mut region = Self::new(base);
        let segments = crate::elf::parse(image, base, region.stack_start() - 2 * IMAGE_SIZE)?;
        region.scrub();
        for (i, seg) in segments.iter().enumerate() {
            core::ptr::copy_nonoverlapping(seg.file.as_ptr(), seg.start as *mut u8, seg.file.len());
            region.ends[i] = seg.end.next_multiple_of(IMAGE_SIZE);
            region.rights[i] = seg.rights;
        }
        Some(region)
    }

    fn stack_start(self) -> usize {
        self.stack_top() - STACK_SIZE
    }

    pub fn stack_top(self) -> usize {
        self.base + REGION_SIZE
    }

    pub fn heap_start(self) -> usize {
        self.ends[2] + IMAGE_SIZE
    }
    pub fn heap_end(self) -> usize {
        self.heap_start() + self.heap_pages * crate::mem::PAGE_SIZE
    }
    fn max_heap_pages(self) -> usize {
        (self.stack_start() - self.heap_start()) / IMAGE_SIZE - 1
    }

    fn grown(self, pages: usize) -> Option<Self> {
        let total = self.heap_pages.checked_add(pages)?;
        if pages == 0 || total > self.max_heap_pages() {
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
        addr >= self.base && addr.checked_add(len).is_some_and(|end| end <= self.ends[2])
            || self.writable(addr, len)
    }

    pub fn writable(self, addr: usize, len: usize) -> bool {
        (addr >= self.ends[1] && addr.checked_add(len).is_some_and(|end| end <= self.ends[2]))
            || (addr >= self.heap_start()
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

    /// pmpcfg0 is fully replaced on every switch, including legacy flat images.
    pub fn activate(self) {
        const TOR: usize = 1 << 3;
        const RW: usize = TOR | 3;
        let config = ((TOR | self.rights[0]) << 8)
            | ((TOR | self.rights[1]) << 16)
            | ((TOR | self.rights[2]) << 24)
            | (RW << 40)
            | (RW << 56);
        unsafe {
            core::arch::asm!(
                "csrw pmpcfg0, zero",
                "csrw pmpaddr0, {image_start}",
                "csrw pmpaddr1, {image_end}",
                "csrw pmpaddr2, {ro_end}",
                "csrw pmpaddr3, {rw_end}",
                "csrw pmpaddr4, {heap_start}",
                "csrw pmpaddr5, {heap_end}",
                "csrw pmpaddr6, {stack_start}",
                "csrw pmpaddr7, {stack_end}",
                "csrw pmpcfg0, {config}",
                image_start = in(reg) self.base >> 2,
                image_end = in(reg) self.ends[0] >> 2,
                ro_end = in(reg) self.ends[1] >> 2,
                rw_end = in(reg) self.ends[2] >> 2,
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
        let full = empty.grown(9).unwrap();
        assert!(full.writable(full.heap_start(), full.heap_pages * crate::mem::PAGE_SIZE));
        assert!(!full.writable(full.heap_end(), 1));
        assert_eq!(full.stack_start() - full.heap_end(), crate::mem::PAGE_SIZE);
        assert!(!full.readable(full.heap_end() - 1, 2));
        assert!(!full.writable(usize::MAX - 1, 4));
    }
    #[test]
    fn oom_overflow_and_zero_do_not_change_geometry() {
        let region = UserRegion::new(0x8040_0000);
        for pages in [0, usize::MAX, 9 + 1] {
            assert!(region.grown(pages).is_none());
        }
        let one = region.grown(1).unwrap();
        assert!(one.grown(usize::MAX).is_none());
        assert_eq!(region.heap_end(), region.heap_start());
    }
}
