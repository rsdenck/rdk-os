//! Physical frames for the RV64 virt guest. The scheduler owns a single hart.
//! One bitmap word covers four aligned 64 KiB process regions or 64 pages.
use core::sync::atomic::{AtomicUsize, Ordering};

pub const DRAM_BASE: usize = 0x8000_0000;
pub const DRAM_SIZE: usize = 256 * 1024 * 1024;
pub const DRAM_END: usize = DRAM_BASE + DRAM_SIZE;
pub const PAGE_SIZE: usize = 4096;
const WORD_PAGES: usize = usize::BITS as usize;
const WORD_BYTES: usize = WORD_PAGES * PAGE_SIZE;
const WORDS: usize = DRAM_SIZE / WORD_BYTES;
const DTB_RESERVE: usize = 2 * 1024 * 1024;
pub const SLOT_PAGES: usize = crate::user_mem::REGION_SIZE / PAGE_SIZE;

struct Pool<const N: usize> {
    used: [AtomicUsize; N],
    first: AtomicUsize,
}

impl<const N: usize> Pool<N> {
    const fn new() -> Self {
        Self {
            used: [const { AtomicUsize::new(0) }; N],
            first: AtomicUsize::new(N),
        }
    }

    // Called once, before starting the scheduler. An uninitialized pool is empty.
    fn init(&self, reserved: usize) {
        assert!(reserved < N * WORD_PAGES);
        let word = reserved / WORD_PAGES;
        self.used[word].store((1 << (reserved % WORD_PAGES)) - 1, Ordering::Relaxed);
        assert_eq!(self.first.swap(word, Ordering::Release), N);
    }

    fn claim(&self, pages: usize) -> Option<usize> {
        if !matches!(pages, 1 | SLOT_PAGES) {
            return None;
        }
        let mask = (1usize << pages) - 1;
        for index in self.first.load(Ordering::Acquire)..N {
            let word = &self.used[index];
            let mut old = word.load(Ordering::Relaxed);
            loop {
                if old == usize::MAX {
                    break;
                }
                let Some(bit) = (0..WORD_PAGES)
                    .step_by(pages)
                    .find(|bit| old & (mask << bit) == 0)
                else {
                    break;
                };
                match word.compare_exchange(
                    old,
                    old | (mask << bit),
                    Ordering::Acquire,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => return Some(index * WORD_PAGES + bit),
                    Err(current) => old = current,
                }
            }
        }
        None
    }

    fn release(&self, page: usize, pages: usize) {
        let mask = ((1usize << pages) - 1) << (page % WORD_PAGES);
        let old = self.used[page / WORD_PAGES].fetch_and(!mask, Ordering::Release);
        assert_eq!(old & mask, mask, "frame ownership lost");
    }

    fn free(&self) -> usize {
        self.used[self.first.load(Ordering::Acquire)..]
            .iter()
            .map(|word| word.load(Ordering::Relaxed).count_zeros() as usize)
            .sum()
    }
}

static POOL: Pool<WORDS> = Pool::new();
static CAPACITY: AtomicUsize = AtomicUsize::new(0);

/// The linker image, fixed-address executables and their gaps are reserved.
/// Keep the last 2 MiB out of circulation for the QEMU device tree.
pub fn init(user_start: usize, user_end: usize) {
    extern "C" {
        static _kernel_end: u8;
    }
    let end = &raw const _kernel_end as usize;
    assert!(DRAM_BASE <= end && end <= user_start && user_start < user_end);
    assert!(user_end <= DRAM_END - DTB_RESERVE);
    assert_eq!(user_end % PAGE_SIZE, 0);
    for word in &POOL.used[WORDS - DTB_RESERVE / WORD_BYTES..] {
        word.store(usize::MAX, Ordering::Relaxed);
    }
    POOL.init((user_end - DRAM_BASE) / PAGE_SIZE);
    CAPACITY.store(POOL.free(), Ordering::Relaxed);
}

pub fn allocated_pages_count() -> usize {
    CAPACITY.load(Ordering::Relaxed) - POOL.free()
}

#[cfg(feature = "oom-recovery-selftest")]
pub fn free_pages_count() -> usize {
    POOL.free()
}

/// Unique ownership. Dropping a process or table returns its allocation once.
#[derive(Debug)]
pub struct Frames {
    page: usize,
    pages: usize,
}

impl Frames {
    fn allocate(pages: usize) -> Option<Self> {
        let page = POOL.claim(pages)?;
        let frames = Self { page, pages };
        // Also clear RAM received from firmware on first use.
        frames.clear();
        Some(frames)
    }

    pub fn process_slot() -> Option<Self> {
        Self::allocate(SLOT_PAGES)
    }

    pub fn page_table() -> Option<Self> {
        Self::allocate(1)
    }

    #[cfg(feature = "oom-recovery-selftest")]
    pub fn retain_one_page_for_fragmentation(self) -> Self {
        assert_eq!(self.pages, SLOT_PAGES);
        let first_page = self.page;
        core::mem::forget(self);
        for offset in 1..SLOT_PAGES {
            drop(Self {
                page: first_page + offset,
                pages: 1,
            });
        }
        Self {
            page: first_page,
            pages: 1,
        }
    }

    pub fn addr(&self) -> usize {
        DRAM_BASE + self.page * PAGE_SIZE
    }

    fn clear(&self) {
        unsafe { core::ptr::write_bytes(self.addr() as *mut u8, 0, self.pages * PAGE_SIZE) };
    }
}

impl Drop for Frames {
    fn drop(&mut self) {
        self.clear();
        POOL.release(self.page, self.pages);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserved_prefix_exhaustion_and_reuse() {
        let pool = Pool::<2>::new();
        assert_eq!(pool.claim(1), None);
        pool.init(65);
        for page in 65..128 {
            assert_eq!(pool.claim(1), Some(page));
        }
        for _ in 0..100 {
            assert_eq!(pool.claim(1), None);
        }
        assert_eq!(pool.free(), 0);
        pool.release(87, 1);
        assert_eq!(pool.claim(1), Some(87));
        assert_eq!(pool.claim(1), None);
    }

    #[test]
    fn fragmented_pool_does_not_partially_reserve_slots() {
        let pool = Pool::<1>::new();
        pool.init(1);
        for page in [16, 32, 48] {
            assert_eq!(pool.claim(16), Some(page));
        }
        assert_eq!(pool.claim(16), None);
        assert_eq!(pool.free(), 15);
        pool.release(32, 16);
        assert_eq!(pool.claim(16), Some(32));
        assert_eq!(pool.claim(1), Some(1));
        for n in [0, 2, 15, 17, usize::MAX] {
            assert_eq!(pool.claim(n), None);
        }
    }

    #[test]
    fn repeated_pressure_fragmentation_and_recovery_preserve_pool() {
        // A small pool makes exhaustion deterministic without relying on the
        // physical layout of the QEMU guest or allocating large host buffers.
        let pool = Pool::<4>::new();
        pool.init(3);
        let initial_free = pool.free();
        let mut held = [None; 16];

        for cycle in 0..128 {
            let mut acquired = 0;
            for slot in &mut held {
                if slot.is_none() {
                    *slot = pool.claim(SLOT_PAGES);
                    acquired += usize::from(slot.is_some());
                }
            }
            assert!(acquired > 0 || held.iter().all(Option::is_some));
            assert_eq!(
                pool.claim(SLOT_PAGES),
                None,
                "full pool must reject allocation"
            );

            // Release alternating slots to create fragmentation, then reclaim
            // them in reverse order. Every successful claim is returned once.
            for index in (cycle % 2..held.len()).step_by(2) {
                if let Some(page) = held[index].take() {
                    pool.release(page, SLOT_PAGES);
                }
            }
            for index in (0..held.len()).rev() {
                if held[index].is_none() {
                    held[index] = pool.claim(SLOT_PAGES);
                }
            }
            for slot in &mut held {
                if let Some(page) = slot.take() {
                    pool.release(page, SLOT_PAGES);
                }
            }
            assert_eq!(pool.free(), initial_free, "cycle leaked physical pages");
        }
    }
}
