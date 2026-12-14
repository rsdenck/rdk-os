//! Fixed-address RV64 ELF profile shared by the kernel and validation firmware.
pub const PAGE: usize = 4096;

#[derive(Clone, Copy, Debug)]
pub struct Segment<'a> {
    pub start: usize,
    pub end: usize,
    pub file: &'a [u8],
    pub rights: usize,
}

fn field<const N: usize>(bytes: &[u8], off: usize) -> Option<[u8; N]> {
    bytes.get(off..off.checked_add(N)?)?.try_into().ok()
}

pub fn parse(bytes: &[u8], base: usize, limit: usize) -> Option<[Segment<'_>; 3]> {
    if base % PAGE != 0 || limit % PAGE != 0 || base >= limit {
        return None;
    }
    let h = bytes.get(..64)?;
    if &h[..7] != b"\x7fELF\x02\x01\x01"
        || u16::from_le_bytes(field(h, 16)?) != 2
        || u16::from_le_bytes(field(h, 18)?) != 243
        || u32::from_le_bytes(field(h, 20)?) != 1
        || usize::from_le_bytes(field(h, 24)?) != base
        || usize::from_le_bytes(field(h, 32)?) != 64
        || u16::from_le_bytes(field(h, 52)?) != 64
        || u16::from_le_bytes(field(h, 54)?) != 56
    {
        return None;
    }
    let count = usize::from(u16::from_le_bytes(field(h, 56)?));
    let mut loads = [None; 3];
    let mut next = base;
    let mut index = 0;
    let mut file_end = 64 + count * 56;
    for ph in bytes.get(64..64 + count * 56)?.chunks_exact(56) {
        match u32::from_le_bytes(field(ph, 0)?) {
            0 | 0x70000003 => continue, // NULL and RISCV_ATTRIBUTES
            1 => (),
            _ => return None,
        }
        let flags = u32::from_le_bytes(field(ph, 4)?);
        let word = |off| Some(usize::from_le_bytes(field(ph, off)?));
        let offset = word(8)?;
        let start = word(16)?;
        let size = word(32)?;
        let memory = word(40)?;
        let end = start.checked_add(memory)?;
        // TOR ranges are contiguous and rounded to the page boundary.
        if flags != *[5, 4, 6].get(index)?
            || start != next
            || word(24)? != start
            || word(48)? != PAGE
            || offset % PAGE != 0
            || offset < file_end
            || size == 0
            || (index == 0 && size < 4)
            || size > memory
            || end > limit
        {
            return None;
        }
        file_end = offset.checked_add(size)?;
        let file = bytes.get(offset..file_end)?;
        let rights =
            ((flags as usize & 4) >> 2) | (flags as usize & 2) | ((flags as usize & 1) << 2); // ELF X/W/R to PMP R/W/X
        loads[index] = Some(Segment {
            start,
            end,
            file,
            rights,
        });
        next = end.next_multiple_of(PAGE);
        index += 1;
    }
    Some([loads[0]?, loads[1]?, loads[2]?])
}
