#![no_std]

//! Display identification for the RDK HDMI driver.

pub const EDID_BLOCK_LEN: usize = 128;
const EDID_HEADER: [u8; 8] = [0, 255, 255, 255, 255, 255, 255, 0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdidError {
    IncompleteBaseBlock,
    InvalidHeader,
    InvalidChecksum,
    UnsupportedRevision,
    InvalidTiming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailedTiming {
    pub pixel_clock_hz: u32,
    pub horizontal_active: u16,
    pub horizontal_blanking: u16,
    pub vertical_active: u16,
    pub vertical_blanking: u16,
    pub interlaced: bool,
}

pub struct Edid<'a> {
    block: &'a [u8; EDID_BLOCK_LEN],
}

impl<'a> Edid<'a> {
    /// Parse the base block of a VESA E-EDID 1.3 or 1.4 record.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, EdidError> {
        let block: &[u8; EDID_BLOCK_LEN] =
            bytes.first_chunk().ok_or(EdidError::IncompleteBaseBlock)?;
        if !block.starts_with(&EDID_HEADER) {
            return Err(EdidError::InvalidHeader);
        }
        if block.iter().copied().fold(0u8, u8::wrapping_add) != 0 {
            return Err(EdidError::InvalidChecksum);
        }
        if !matches!((block[18], block[19]), (1, 3 | 4)) {
            return Err(EdidError::UnsupportedRevision);
        }
        Ok(Self { block })
    }

    pub fn extension_count(&self) -> u8 {
        self.block[126]
    }

    /// Iterate timing descriptors in the base block, in display-provided order.
    /// Monitor text descriptors and unused slots have a zero pixel-clock field.
    pub fn timings(&self) -> impl Iterator<Item = Result<DetailedTiming, EdidError>> + '_ {
        self.block[54..126]
            .chunks_exact(18)
            .filter_map(|descriptor| {
                let clock = u16::from_le_bytes([descriptor[0], descriptor[1]]);
                if clock == 0 {
                    return None;
                }

                let pack = |low: u8, high: u8| u16::from(low) | (u16::from(high) << 8);
                let timing = DetailedTiming {
                    pixel_clock_hz: u32::from(clock) * 10_000,
                    horizontal_active: pack(descriptor[2], descriptor[4] >> 4),
                    horizontal_blanking: pack(descriptor[3], descriptor[4] & 0x0f),
                    vertical_active: pack(descriptor[5], descriptor[7] >> 4),
                    vertical_blanking: pack(descriptor[6], descriptor[7] & 0x0f),
                    interlaced: descriptor[17] & 0x80 != 0,
                };
                Some(
                    if timing.horizontal_active == 0
                        || timing.vertical_active == 0
                        || timing.horizontal_blanking == 0
                        || timing.vertical_blanking == 0
                    {
                        Err(EdidError::InvalidTiming)
                    } else {
                        Ok(timing)
                    },
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checksum(block: &mut [u8; EDID_BLOCK_LEN]) {
        block[127] = 0u8.wrapping_sub(block[..127].iter().copied().fold(0, u8::wrapping_add));
    }

    fn monitor() -> [u8; EDID_BLOCK_LEN] {
        let mut block = [0; EDID_BLOCK_LEN];
        block[..8].copy_from_slice(&EDID_HEADER);
        block[18] = 1;
        block[19] = 4;
        block[57] = 0xfc; // Monitor-name descriptor, before the timing.
        block[72..80].copy_from_slice(&[0x02, 0x3a, 0x80, 0x18, 0x71, 0x38, 0x2d, 0x40]);
        block[126] = 1;
        checksum(&mut block);
        block
    }

    #[test]
    fn decodes_1080p_timing() {
        let block = monitor();
        let edid = Edid::parse(&block).unwrap();
        assert_eq!(edid.extension_count(), 1);
        let mut timings = edid.timings();
        assert_eq!(
            timings.next(),
            Some(Ok(DetailedTiming {
                pixel_clock_hz: 148_500_000,
                horizontal_active: 1920,
                horizontal_blanking: 280,
                vertical_active: 1080,
                vertical_blanking: 45,
                interlaced: false,
            }))
        );
        assert_eq!(timings.next(), None);
    }

    #[test]
    fn rejects_truncation_and_corruption() {
        let mut block = monitor();
        assert_eq!(
            Edid::parse(&block[..127]).err(),
            Some(EdidError::IncompleteBaseBlock)
        );
        block[72] ^= 1;
        assert_eq!(Edid::parse(&block).err(), Some(EdidError::InvalidChecksum));
    }

    #[test]
    fn rejects_zero_active_width() {
        let mut block = monitor();
        block[74] = 0;
        block[76] &= 0x0f;
        checksum(&mut block);
        let edid = Edid::parse(&block).unwrap();
        assert_eq!(edid.timings().next(), Some(Err(EdidError::InvalidTiming)));
    }
}
