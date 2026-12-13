//! Experimental RDKFS format primitives, independent of kernel and host APIs.
//! This codec does not implement formatting, mounting or file operations.
#![no_std]
#![forbid(unsafe_code)]

pub const BLOCK_SIZE: usize = 4096;
pub const FORMAT_VERSION: u32 = 0;
const MAGIC: &[u8; 8] = b"RDKFS\0\0\0";
const CHECKSUM: core::ops::Range<usize> = 48..52;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Length,
    Magic,
    Version,
    BlockSize,
    Features,
    Reserved,
    Checksum,
    Geometry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Superblock {
    pub total_blocks: u64,
    pub root_block: u64,
    pub generation: u64,
}

impl Superblock {
    fn validate(self, volume_bytes: u64) -> Result<Self, Error> {
        let bytes = self
            .total_blocks
            .checked_mul(BLOCK_SIZE as u64)
            .ok_or(Error::Geometry)?;
        if self.total_blocks < 3
            || self.root_block < 2
            || self.root_block >= self.total_blocks
            || bytes > volume_bytes
        {
            return Err(Error::Geometry);
        }
        Ok(self)
    }
    pub fn encode(self, volume_bytes: u64) -> Result<[u8; BLOCK_SIZE], Error> {
        self.validate(volume_bytes)?;
        let mut bytes = [0; BLOCK_SIZE];
        bytes[..8].copy_from_slice(MAGIC);
        bytes[8..12].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
        bytes[12..16].copy_from_slice(&(BLOCK_SIZE as u32).to_le_bytes());
        bytes[16..24].copy_from_slice(&self.total_blocks.to_le_bytes());
        bytes[24..32].copy_from_slice(&self.root_block.to_le_bytes());
        bytes[32..40].copy_from_slice(&self.generation.to_le_bytes());
        let checksum = superblock_crc(&bytes);
        bytes[CHECKSUM].copy_from_slice(&checksum.to_le_bytes());
        Ok(bytes)
    }
    pub fn decode(bytes: &[u8], volume_bytes: u64) -> Result<Self, Error> {
        if bytes.len() != BLOCK_SIZE {
            return Err(Error::Length);
        }
        if &bytes[..8] != MAGIC {
            return Err(Error::Magic);
        }
        // Fixed-size indexing is safe after the length check, including on hostile input.
        let u32_at = |i| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        let u64_at = |i| {
            u64::from_le_bytes([
                bytes[i],
                bytes[i + 1],
                bytes[i + 2],
                bytes[i + 3],
                bytes[i + 4],
                bytes[i + 5],
                bytes[i + 6],
                bytes[i + 7],
            ])
        };
        if u32_at(48) != superblock_crc(bytes) {
            return Err(Error::Checksum);
        }
        if u32_at(8) != FORMAT_VERSION {
            return Err(Error::Version);
        }
        if u32_at(12) != BLOCK_SIZE as u32 {
            return Err(Error::BlockSize);
        }
        if u64_at(40) != 0 {
            return Err(Error::Features);
        }
        if bytes[52..].iter().any(|b| *b != 0) {
            return Err(Error::Reserved);
        }
        Self {
            total_blocks: u64_at(16),
            root_block: u64_at(24),
            generation: u64_at(32),
        }
        .validate(volume_bytes)
    }
}

fn crc_step(crc: u32, byte: u8) -> u32 {
    let mut value = crc ^ u32::from(byte);
    for _ in 0..8 {
        value = (value >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(value & 1));
    }
    value
}
fn superblock_crc(bytes: &[u8]) -> u32 {
    !bytes.iter().enumerate().fold(u32::MAX, |crc, (i, b)| {
        crc_step(crc, if CHECKSUM.contains(&i) { 0 } else { *b })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Superblock {
        Superblock {
            total_blocks: 1024,
            root_block: 2,
            generation: 1,
        }
    }
    fn fix_crc(bytes: &mut [u8; BLOCK_SIZE]) {
        let crc = superblock_crc(bytes);
        bytes[CHECKSUM].copy_from_slice(&crc.to_le_bytes());
    }
    #[test]
    fn roundtrip_and_wire_layout() {
        let b = sample().encode(4194304).unwrap();
        assert_eq!(&b[..8], MAGIC);
        assert_eq!(&b[16..24], &1024u64.to_le_bytes());
        assert_eq!(Superblock::decode(&b, 4194304), Ok(sample()));
    }
    #[test]
    fn detects_each_single_byte_corruption() {
        let b = sample().encode(4194304).unwrap();
        for i in 0..BLOCK_SIZE {
            let mut damaged = b;
            damaged[i] ^= 1;
            assert!(Superblock::decode(&damaged, 4194304).is_err());
        }
    }
    #[test]
    fn rejects_truncation_and_bad_geometry() {
        let b = sample().encode(4194304).unwrap();
        for size in [0, 1, 7, 48, 4095] {
            assert_eq!(Superblock::decode(&b[..size], 4194304), Err(Error::Length));
        }
        assert_eq!(Superblock::decode(&b, 4096), Err(Error::Geometry));
        for (total, root) in [
            (0, 2),
            (2, 2),
            (1024, 0),
            (1024, 1),
            (1024, 1024),
            (u64::MAX, 2),
        ] {
            assert_eq!(
                Superblock {
                    total_blocks: total,
                    root_block: root,
                    generation: 0
                }
                .encode(u64::MAX),
                Err(Error::Geometry)
            );
        }
    }
    #[test]
    fn rejects_unsupported_semantics_even_with_valid_checksum() {
        let b = sample().encode(4194304).unwrap();
        for (offset, error) in [
            (8, Error::Version),
            (12, Error::BlockSize),
            (40, Error::Features),
            (52, Error::Reserved),
        ] {
            let mut changed = b;
            changed[offset] ^= 1;
            fix_crc(&mut changed);
            assert_eq!(Superblock::decode(&changed, 4194304), Err(error));
        }
    }
    #[test]
    fn crc_matches_known_ieee_vector() {
        assert_eq!(
            !b"123456789"
                .iter()
                .fold(u32::MAX, |crc, b| crc_step(crc, *b)),
            0xcbf4_3926
        );
    }
}
