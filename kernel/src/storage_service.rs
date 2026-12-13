//! Typed authorization contract for the kernel-owned block service.
//! IPC payloads never contain DMA addresses or guest physical pointers.

use crate::block::{Request, RequestError, SECTOR_SIZE};

pub const OP_READ: u8 = 1;
pub const OP_WRITE: u8 = 2;
pub const OP_FLUSH: u8 = 3;
pub const REQUEST_LEN: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestMessage {
    pub op: u8,
    pub sector: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denial {
    Malformed,
    MissingRead,
    MissingWrite,
    Bounds,
}

impl RequestMessage {
    pub fn decode(bytes: &[u8]) -> Result<Self, Denial> {
        if bytes.len() != REQUEST_LEN || bytes[1..8].iter().any(|b| *b != 0) {
            return Err(Denial::Malformed);
        }
        let op = bytes[0];
        if !(OP_READ..=OP_FLUSH).contains(&op) {
            return Err(Denial::Malformed);
        }
        let sector = u64::from_le_bytes(bytes[8..16].try_into().map_err(|_| Denial::Malformed)?);
        if op == OP_FLUSH && sector != 0 {
            return Err(Denial::Malformed);
        }
        Ok(Self { op, sector })
    }

    pub fn authorize(self, rights: u8, capacity: u64) -> Result<Option<Request>, Denial> {
        let needed = match self.op {
            OP_READ => crate::proc::HandleRight::Read as u8,
            OP_WRITE => crate::proc::HandleRight::Write as u8,
            OP_FLUSH => crate::proc::HandleRight::Write as u8,
            _ => return Err(Denial::Malformed),
        };
        if rights & needed == 0 {
            return Err(if self.op == OP_READ {
                Denial::MissingRead
            } else {
                Denial::MissingWrite
            });
        }
        if self.op == OP_FLUSH {
            return Ok(None);
        }
        Request::new(self.sector, SECTOR_SIZE, capacity)
            .map(Some)
            .map_err(|e| match e {
                RequestError::Empty
                | RequestError::Unaligned
                | RequestError::TooLarge
                | RequestError::OutOfBounds => Denial::Bounds,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn message(op: u8, sector: u64) -> [u8; REQUEST_LEN] {
        let mut b = [0; REQUEST_LEN];
        b[0] = op;
        b[8..].copy_from_slice(&sector.to_le_bytes());
        b
    }
    #[test]
    fn rights_are_operation_specific_and_bounds_checked() {
        assert_eq!(
            RequestMessage::decode(&message(OP_READ, 2))
                .unwrap()
                .authorize(crate::proc::HandleRight::Read as u8, 8)
                .unwrap()
                .unwrap()
                .sector(),
            2
        );
        assert_eq!(
            RequestMessage::decode(&message(OP_WRITE, 2))
                .unwrap()
                .authorize(crate::proc::HandleRight::Read as u8, 8),
            Err(Denial::MissingWrite)
        );
        assert_eq!(
            RequestMessage::decode(&message(OP_READ, 8))
                .unwrap()
                .authorize(crate::proc::HandleRight::Read as u8, 8),
            Err(Denial::Bounds)
        );
        assert_eq!(
            RequestMessage::decode(&message(OP_FLUSH, 0))
                .unwrap()
                .authorize(crate::proc::HandleRight::Write as u8, 8),
            Ok(None)
        );
    }
    #[test]
    fn malformed_messages_are_rejected() {
        assert_eq!(RequestMessage::decode(&[0; 3]), Err(Denial::Malformed));
        let mut b = message(OP_READ, 0);
        b[3] = 1;
        assert_eq!(RequestMessage::decode(&b), Err(Denial::Malformed));
    }
}

// One private session endpoint. The capability table is checked by IPC_SEND;
// rights and identity come from the kernel, never from request bytes.
#[cfg(not(test))]
static mut SESSION: Option<(u32, u32)> = None;
#[cfg(not(test))]
static mut STAGING: [u8; 512] = [0; 512];
#[cfg(not(test))]
static mut STAGED: u8 = 0;
#[cfg(not(test))]
static mut STAGED_SECTOR: u64 = 0;
#[cfg(not(test))]
pub fn open(owner: u32, client: u32) -> u32 {
    let endpoint =
        crate::ipc::create_endpoint("storage-session", owner, 1).expect("storage session");
    let handle = crate::proc::proc_get_mut(client)
        .expect("storage client")
        .handle_table
        .add(crate::proc::Handle {
            id: 0,
            endpoint_id: endpoint,
            owner_pid: client,
            rights: crate::proc::HandleRight::Send as u8
                | crate::proc::HandleRight::Receive as u8
                | crate::proc::HandleRight::Read as u8,
        })
        .expect("storage capability");
    unsafe {
        SESSION = Some((endpoint, client));
    }
    handle
}
#[cfg(not(test))]
pub fn handles(endpoint: u32) -> bool {
    unsafe { SESSION.is_some_and(|(id, _)| id == endpoint) }
}

/// Synchronous kernel service invoked only after syscall buffer/handle checks.
/// Read replies: status byte + 16 request bytes + first 64 bytes of sector.
/// Writes are refused until a bounded data transfer protocol is integrated.
#[cfg(not(test))]
pub fn submit(
    endpoint: u32,
    pid: u32,
    rights: u8,
    bytes: &[u8],
) -> Result<(), crate::ipc::IPCError> {
    if unsafe { SESSION != Some((endpoint, pid)) } {
        return Err(crate::ipc::IPCError::InvalidArg);
    }
    // Reserve reply capacity before any device access.
    let ep = crate::ipc::get_endpoint(endpoint).ok_or(crate::ipc::IPCError::EndpointNotFound)?;
    if ep.count >= ep.capacity {
        return Err(crate::ipc::IPCError::QueueFull);
    }
    let mut reply = [0u8; 81];
    let mut length = 1;
    // Version 1 extensions: byte 1 = chunk index 0..7. Op 4 stages
    // exactly 64 bytes; op 2 commits only after all eight chunks exist.
    let chunk = bytes.get(1).copied().unwrap_or(255);
    let op = bytes.first().copied().unwrap_or(0);
    let staging = op == 4;
    let mut header = [0u8; 16];
    let valid = bytes.len() == if staging { 80 } else { 16 };
    if !valid || chunk > 7 || (op != OP_READ && !staging && chunk != 0) {
        reply[0] = 2;
    } else {
        header.copy_from_slice(&bytes[..16]);
        header[1] = 0;
        if staging {
            header[0] = OP_WRITE;
        }
        match RequestMessage::decode(&header) {
            Err(_) => reply[0] = 2,
            Ok(request) => {
                let capacity = crate::drivers::virtio_block::capacity().unwrap_or(0);
                match request.authorize(rights, u64::MAX) {
                    Err(_) => reply[0] = 1,
                    Ok(_) if capacity == 0 => reply[0] = 4,
                    Ok(_) if request.authorize(rights, capacity).is_err() => reply[0] = 5,
                    Ok(_) if staging => unsafe {
                        if STAGED != 0 && STAGED_SECTOR != request.sector {
                            STAGED = 0;
                            STAGING = [0; 512];
                        }
                        STAGED_SECTOR = request.sector;
                        let start = chunk as usize * 64;
                        (&mut *(&raw mut STAGING))[start..start + 64].copy_from_slice(&bytes[16..]);
                        STAGED |= 1 << chunk;
                    },
                    Ok(_) if request.op == OP_WRITE => unsafe {
                        if STAGED != 255 || STAGED_SECTOR != request.sector {
                            reply[0] = 7;
                        } else {
                            let mut data = STAGING;
                            STAGED = 0;
                            STAGING = [0; 512];
                            if crate::drivers::virtio_block::write_sector(request.sector, &mut data)
                                .is_err()
                            {
                                reply[0] = 6;
                            }
                        }
                    },
                    Ok(_) if request.op == OP_FLUSH => {
                        if crate::drivers::virtio_block::flush().is_err() {
                            reply[0] = 6;
                        }
                    }
                    Ok(_) => {
                        let mut sector = [0u8; 512];
                        if crate::drivers::virtio_block::read_sector(request.sector, &mut sector)
                            .is_err()
                        {
                            reply[0] = 6;
                        } else {
                            reply[1..17].copy_from_slice(bytes);
                            let start = chunk as usize * 64;
                            reply[17..].copy_from_slice(&sector[start..start + 64]);
                            length = reply.len();
                        }
                    }
                }
            }
        }
    }
    crate::ipc::send(endpoint, ep.owner_pid, reply.as_ptr(), length)
}

#[cfg(feature = "storage-selftest")]
pub fn test_write_handle(client: u32) -> u32 {
    let endpoint = unsafe { SESSION.unwrap().0 };
    crate::proc::proc_get_mut(client)
        .unwrap()
        .handle_table
        .add(crate::proc::Handle {
            id: 0,
            endpoint_id: endpoint,
            owner_pid: client,
            rights: 4 | 8 | 1 | 2,
        })
        .unwrap()
}
