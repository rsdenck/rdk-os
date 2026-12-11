//! Bounds checked requests for sector-addressed block devices.
//! Transport drivers must validate before publishing DMA descriptors.

pub const SECTOR_SIZE: usize = 512;

#[derive(Debug, PartialEq, Eq)]
pub enum RequestError {
    Empty,
    Unaligned,
    TooLarge,
    OutOfBounds,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    sector: u64,
    bytes: u32,
}

impl Request {
    pub fn new(sector: u64, bytes: usize, capacity: u64) -> Result<Self, RequestError> {
        if bytes == 0 {
            return Err(RequestError::Empty);
        }
        if bytes % SECTOR_SIZE != 0 {
            return Err(RequestError::Unaligned);
        }
        let bytes = u32::try_from(bytes).map_err(|_| RequestError::TooLarge)?;
        let sectors = u64::from(bytes) / SECTOR_SIZE as u64;
        let end = sector
            .checked_add(sectors)
            .ok_or(RequestError::OutOfBounds)?;
        if end > capacity {
            return Err(RequestError::OutOfBounds);
        }
        Ok(Self { sector, bytes })
    }

    pub fn sector(&self) -> u64 {
        self.sector
    }
    pub fn bytes(&self) -> u32 {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_last_sector_and_exact_capacity() {
        let request = Request::new(7, 512, 8).unwrap();
        assert_eq!((request.sector(), request.bytes()), (7, 512));
        assert!(Request::new(0, 4096, 8).is_ok());
    }

    #[test]
    fn rejects_invalid_buffers() {
        assert_eq!(Request::new(0, 0, 8), Err(RequestError::Empty));
        assert_eq!(Request::new(0, 513, 8), Err(RequestError::Unaligned));
        assert_eq!(
            Request::new(0, u32::MAX as usize + 1, u64::MAX),
            Err(RequestError::TooLarge)
        );
    }

    #[test]
    fn rejects_overrun_and_overflow() {
        for (sector, bytes, capacity) in [
            (8, 512, 8),
            (7, 1024, 8),
            (0, 512, 0),
            (u64::MAX, 512, u64::MAX),
        ] {
            assert_eq!(
                Request::new(sector, bytes, capacity),
                Err(RequestError::OutOfBounds)
            );
        }
    }
}
