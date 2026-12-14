//! Inactive Sv39 trees. PMP still enforces isolation on the running hart.
//! Each address space owns its table frames. Mapped data belongs to the caller.
use crate::mem::{Frames, DRAM_BASE, DRAM_END, PAGE_SIZE};

pub const PTE_V: usize = 1;
pub const PTE_R: usize = 2;
pub const PTE_W: usize = 4;
pub const PTE_X: usize = 8;
pub const PTE_U: usize = 16;
pub const PTE_A: usize = 64;
pub const PTE_D: usize = 128;
const ACCESS: usize = PTE_R | PTE_W | PTE_X;
const UART_MMIO_BASE: usize = 0x1000_0000;
const MAX_TABLES: usize = 16;

fn indices(addr: usize) -> [usize; 3] {
    [(addr >> 30) & 511, (addr >> 21) & 511, (addr >> 12) & 511]
}

fn entry(frame: &Frames, index: usize) -> *mut usize {
    debug_assert!(index < 512);
    (frame.addr() as *mut usize).wrapping_add(index)
}

#[derive(Debug, PartialEq, Eq)]
pub enum MapError {
    Invalid,
    Occupied,
    NoMemory,
}

/// Tables are private, bounded and reclaimed together, even on early return.
pub struct AddressSpace {
    root: Frames,
    children: [Option<Frames>; MAX_TABLES],
    count: usize,
    is_kernel: bool,
}

impl AddressSpace {
    pub fn user_space() -> Option<Self> {
        Some(Self {
            root: Frames::page_table()?,
            children: [const { None }; MAX_TABLES],
            count: 0,
            is_kernel: false,
        })
    }

    pub fn kernel_space() -> Option<Self> {
        let mut space = Self::user_space()?;
        space.is_kernel = true;
        // Partial identity map for the early-code and UART regression only.
        for i in 0..4 {
            let addr = DRAM_BASE + i * PAGE_SIZE;
            space.map_page(addr, addr, PTE_R | PTE_X).ok()?;
        }
        space
            .map_page(UART_MMIO_BASE, UART_MMIO_BASE, PTE_R | PTE_W)
            .ok()?;
        Some(space)
    }

    pub fn pgd_paddr(&self) -> usize {
        self.root.addr()
    }

    fn child(&self, pte: usize) -> Option<&Frames> {
        if pte & 1023 != PTE_V {
            return None;
        }
        self.children[..self.count]
            .iter()
            .flatten()
            .find(|page| page.addr() >> 12 == pte >> 10)
    }

    pub fn map_page(&mut self, va: usize, pa: usize, flags: usize) -> Result<(), MapError> {
        if va >= 1 << 38
            || (va | pa) % PAGE_SIZE != 0
            || !((DRAM_BASE..DRAM_END).contains(&pa) || (self.is_kernel && pa == UART_MMIO_BASE))
            || flags & !(ACCESS | PTE_U | PTE_A | PTE_D) != 0
            || flags & (PTE_R | PTE_X) == 0
            || (flags & PTE_W != 0 && flags & PTE_X != 0)
            || (flags & PTE_U != 0) == self.is_kernel
        {
            return Err(MapError::Invalid);
        }
        let path = indices(va);
        let mut table = &self.root;
        for level in 0..2 {
            let slot = entry(table, path[level]);
            let old = unsafe { slot.read() };
            if old != 0 {
                table = self.child(old).ok_or(MapError::Invalid)?;
                continue;
            }
            // Reserve the entire missing path before publishing a single PTE.
            let need = 2 - level;
            if self.count + need > MAX_TABLES {
                return Err(MapError::NoMemory);
            }
            let first = Frames::page_table().ok_or(MapError::NoMemory)?;
            let first_pte = (first.addr() >> 12) << 10 | PTE_V;
            if need == 2 {
                let second = Frames::page_table().ok_or(MapError::NoMemory)?;
                unsafe {
                    entry(&first, path[1]).write((second.addr() >> 12) << 10 | PTE_V);
                }
                self.children[self.count + 1] = Some(second);
            }
            self.children[self.count] = Some(first);
            self.count += need;
            unsafe {
                slot.write(first_pte);
            }
            table = self.children[self.count - 1].as_ref().unwrap();
            break;
        }
        let slot = entry(table, path[2]);
        if unsafe { slot.read() } != 0 {
            return Err(MapError::Occupied);
        }
        unsafe {
            slot.write((pa >> 12) << 10 | flags | PTE_V);
        }
        Ok(())
    }

    pub fn translate(&self, va: usize) -> Option<(usize, usize)> {
        if va >= 1 << 38 {
            return None;
        }
        let [a, b, c] = indices(va);
        let middle = self.child(unsafe { entry(&self.root, a).read() })?;
        let leaf = self.child(unsafe { entry(middle, b).read() })?;
        let pte = unsafe { entry(leaf, c).read() };
        if pte & PTE_V == 0 || pte & ACCESS == 0 {
            return None;
        }
        Some((((pte >> 10) << 12) | (va & 4095), pte))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessResult {
    Ok,
    PermissionDenied,
    PageNotMapped,
    OutOfRange,
}

pub fn check_access_space(
    space: &AddressSpace,
    va: usize,
    read: bool,
    write: bool,
    execute: bool,
) -> AccessResult {
    if va >= 1 << 38 {
        return AccessResult::OutOfRange;
    }
    let Some((_, pte)) = space.translate(va) else {
        return AccessResult::PageNotMapped;
    };
    let required = read as usize * PTE_R | write as usize * PTE_W | execute as usize * PTE_X;
    if pte & required != required {
        AccessResult::PermissionDenied
    } else {
        AccessResult::Ok
    }
}

/// Exercise real physical frames without enabling SATP or accessing mapped data.
#[cfg(not(test))]
pub fn reclamation_selftest() {
    use crate::mem::allocated_pages_count;
    let before = allocated_pages_count();
    for _ in 0..64 {
        {
            let space = AddressSpace::kernel_space().expect("identity tree");
            assert_eq!(space.translate(UART_MMIO_BASE).unwrap().0, UART_MMIO_BASE);
            assert_eq!(space.translate(DRAM_BASE + 17).unwrap().0, DRAM_BASE + 17);
            assert_eq!(
                check_access_space(&space, DRAM_BASE, false, true, false),
                AccessResult::PermissionDenied
            );
        }
        assert_eq!(allocated_pages_count(), before);
        {
            let mut space = AddressSpace::user_space().expect("user tree");
            let data = Frames::process_slot().expect("mapped data");
            let flags = PTE_U | PTE_R | PTE_W;
            // Distinct VPN2 and VPN1 with identical VPN0 must not alias.
            for (i, va) in [0, 1 << 21, 1 << 30].into_iter().enumerate() {
                space
                    .map_page(va, data.addr() + i * PAGE_SIZE, flags)
                    .unwrap();
            }
            assert_eq!(space.translate(1).unwrap().0, data.addr() + 1);
            assert_eq!(space.translate(1 << 21).unwrap().0, data.addr() + PAGE_SIZE);
            assert_eq!(
                space.translate(1 << 30).unwrap().0,
                data.addr() + 2 * PAGE_SIZE
            );
            assert_eq!(
                space.map_page(0, data.addr(), flags),
                Err(MapError::Occupied)
            );
            assert_eq!(
                space.map_page(4096, data.addr(), flags | PTE_X),
                Err(MapError::Invalid)
            );
            for i in 2..7 {
                space.map_page(i << 30, data.addr(), flags).unwrap();
            }
            // Fifteen children in use. A fresh VPN2 would need two more.
            let occupied = allocated_pages_count();
            assert_eq!(
                space.map_page(7 << 30, data.addr(), flags),
                Err(MapError::NoMemory)
            );
            assert_eq!(space.translate(7 << 30), None);
            assert_eq!(allocated_pages_count(), occupied);
            space.map_page(2 << 21, data.addr(), flags).unwrap();
            drop(space);
        }
        assert_eq!(allocated_pages_count(), before);
    }
    crate::uart::uart_write_line("RDK:M006:MEM:SV39:RECLAIM:OK");
}
