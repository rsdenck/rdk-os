//! Typed authorization contract for the kernel-owned block service.
//! IPC payloads never contain DMA addresses or guest physical pointers.

use crate::block::{Request, RequestError, SECTOR_SIZE};

pub const OP_READ: u8 = 1;
pub const OP_WRITE: u8 = 2;
pub const OP_FLUSH: u8 = 3;
pub const REQUEST_LEN: usize = 16;
pub const MAX_SESSIONS: usize = 4;

fn free_session_slot(occupied: &[bool; MAX_SESSIONS]) -> Option<usize> {
    occupied.iter().position(|is_occupied| !is_occupied)
}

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

    #[test]
    fn session_capacity_exhaustion_is_reported_without_overflow() {
        let all_free = [false; MAX_SESSIONS];
        assert_eq!(free_session_slot(&all_free), Some(0));

        let mut partially_used = [true; MAX_SESSIONS];
        partially_used[2] = false;
        assert_eq!(free_session_slot(&partially_used), Some(2));
        assert_eq!(free_session_slot(&[true; MAX_SESSIONS]), None);
    }
}

#[cfg(not(test))]
mod runtime {
    use super::*;
    use crate::{ipc, proc};
    const SLOTS: usize = MAX_SESSIONS;
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum OpenError {
        SessionsFull,
        ClientNotFound,
        EndpointUnavailable,
        HandleTableFull,
    }
    #[derive(Clone, Copy)]
    struct Session {
        endpoint: u32,
        pid: u32,
        owner: u32,
        handle: u32,
        staging: [u8; 512],
        mask: u8,
        sector: u64,
        pending: bool,
        bytes: [u8; 80],
        len: usize,
    }
    impl Session {
        const EMPTY: Self = Self {
            endpoint: 0,
            pid: 0,
            owner: 0,
            handle: 0,
            staging: [0; 512],
            mask: 0,
            sector: 0,
            pending: false,
            bytes: [0; 80],
            len: 0,
        };
    }
    static mut SESSIONS: [Session; SLOTS] = [Session::EMPTY; SLOTS];
    static mut NEXT: usize = 0;
    // (session, operation, reply header). At most one DMA request is in flight.
    static mut ACTIVE: Option<(usize, u8, [u8; 16])> = None;
    static mut RECOVERIES: u8 = 0;
    static mut OFFLINE: bool = false;
    static mut FAULT_INJECTED: bool = false;
    static mut INTERRUPT_PENDING: bool = false;
    #[cfg(feature = "storage-recovery-irq-selftest")]
    static mut IRQ_COMPLETION_PENDING: bool = false;
    #[cfg(feature = "storage-recovery-selftest")]
    static mut TRACE_RECOVERY_ENDPOINT: u32 = 0;

    #[cfg(feature = "storage-recovery-selftest")]
    fn trace_recovery_header(stage: &str, bytes: &[u8]) {
        crate::uart::uart_write_str("RDK:STORAGE:RECOVERY:TRACE:");
        crate::uart::uart_write_str(stage);
        crate::uart::uart_write_str(":");
        for byte in bytes.iter().take(16) {
            crate::uart::uart_write_hex(*byte as usize);
            crate::uart::uart_write_str(",");
        }
        crate::uart::uart_write_line("");
    }

    /// Defer storage work after acknowledging a device interrupt.
    pub fn notify_interrupt() {
        unsafe {
            INTERRUPT_PENDING = true;
            #[cfg(feature = "storage-recovery-irq-selftest")]
            if (&raw const ACTIVE).read().is_some() {
                IRQ_COMPLETION_PENDING = true;
            }
        }
    }

    #[cfg(feature = "storage-recovery-irq-selftest")]
    pub fn take_active_irq_completion() -> bool {
        unsafe {
            let pending = IRQ_COMPLETION_PENDING;
            IRQ_COMPLETION_PENDING = false;
            pending
        }
    }

    pub fn take_interrupt_pending() -> bool {
        unsafe {
            let pending = INTERRUPT_PENDING;
            INTERRUPT_PENDING = false;
            pending
        }
    }
    pub fn open(owner: u32, client: u32) -> Result<u32, OpenError> {
        unsafe {
            let sessions = &mut *(&raw mut SESSIONS);
            let occupied = core::array::from_fn(|index| sessions[index].endpoint != 0);
            let slot = free_session_slot(&occupied).ok_or(OpenError::SessionsFull)?;
            if proc::proc_get(client).is_none() {
                return Err(OpenError::ClientNotFound);
            }
            let endpoint = ipc::create_endpoint("storage-session", owner, 1)
                .ok_or(OpenError::EndpointUnavailable)?;
            let Some(handle) = proc::proc_get_mut(client)
                .and_then(|process| process.handle_table.add(proc::Handle {
                    id: 0,
                    endpoint_id: endpoint,
                    owner_pid: client,
                    rights: 4 | 8 | 1,
                })) else {
                    let _ = ipc::close_owned(endpoint, owner);
                    return Err(OpenError::HandleTableFull);
                };
            sessions[slot] = Session {
                endpoint,
                pid: client,
                owner,
                ..Session::EMPTY
            };
            Ok(handle)
        }
    }
    pub fn handles(endpoint: u32) -> bool {
        unsafe {
            (&*(&raw const SESSIONS))
                .iter()
                .any(|s| s.endpoint != 0 && s.endpoint == endpoint)
        }
    }
    pub fn submit(
        endpoint: u32,
        pid: u32,
        handle: u32,
        _rights: u8,
        bytes: &[u8],
    ) -> Result<(), ipc::IPCError> {
        unsafe {
            let slot = (&*(&raw const SESSIONS))
                .iter()
                .position(|s| s.endpoint == endpoint && s.pid == pid)
                .ok_or(ipc::IPCError::InvalidArg)?;
            let s = &mut (&mut *(&raw mut SESSIONS))[slot];
            let ep = ipc::get_endpoint(endpoint).ok_or(ipc::IPCError::EndpointNotFound)?;
            if s.pending || ACTIVE.is_some_and(|(i, _, _)| i == slot) || ep.count != 0 {
                return Err(ipc::IPCError::QueueFull);
            }
            if bytes.len() > 80 {
                return Err(ipc::IPCError::InvalidArg);
            }
            s.bytes.fill(0);
            s.bytes[..bytes.len()].copy_from_slice(bytes);
            s.len = bytes.len();
            s.handle = handle;
            s.pending = true;
            #[cfg(feature = "storage-recovery-selftest")]
            if TRACE_RECOVERY_ENDPOINT == endpoint {
                trace_recovery_header("ACCEPTED", &s.bytes[..s.len]);
            }
            Ok(())
        }
    }
    pub fn client_exit(pid: u32) {
        unsafe {
            for (slot, s) in (&mut *(&raw mut SESSIONS)).iter_mut().enumerate() {
                if s.pid != pid {
                    continue;
                }
                s.pending = false;
                s.mask = 0;
                s.staging.fill(0);
                s.bytes.fill(0);
                ipc::close_owned(s.endpoint, s.owner);
                if ACTIVE.is_some_and(|(i, _, _)| i == slot) {
                    s.pid = 0;
                } else {
                    *s = Session::EMPTY;
                }
            }
        }
    }
    fn reply(s: &Session, status: u8, header: &[u8; 16], data: Option<&[u8; 512]>) {
        let mut bytes = [0u8; 81];
        bytes[0] = status;
        let len = if let Some(data) = data {
            bytes[1..17].copy_from_slice(header);
            let start = header[1] as usize * 64;
            bytes[17..].copy_from_slice(&data[start..start + 64]);
            81
        } else {
            1
        };
        // Capacity was reserved at acceptance; only the kernel can publish here.
        if proc::proc_get(s.pid).is_some() {
            let _ = ipc::send(s.endpoint, s.owner, bytes.as_ptr(), len);
        }
    }
    fn rights(s: &Session) -> Option<u8> {
        proc::proc_handle_rights(s.pid, s.handle)
            .filter(|(ep, r)| *ep == s.endpoint && r & 4 != 0)
            .map(|(_, r)| r)
    }
    /// Bounded work at each timer tick: one completion and one queued request.
    pub fn poll() {
        unsafe {
            let sessions = &mut *(&raw mut SESSIONS);
            if let Some((slot, op, header)) = ACTIVE {
                let mut data = [0u8; 512];
                let completion = crate::drivers::virtio_block::complete(&mut data);
                if let Some(result) = completion {
                    ACTIVE = None;
                    let s = sessions[slot];
                    if result.is_ok() {
                        let allowed =
                            rights(&s).is_some_and(|r| r & if op == OP_READ { 1 } else { 2 } != 0);
                        reply(
                            &s,
                            if allowed {
                                0
                            } else if op == OP_READ {
                                1
                            } else {
                                8
                            },
                            &header,
                            if allowed && op == OP_READ {
                                Some(&data)
                            } else {
                                None
                            },
                        );
                    } else {
                        if let Err(error) = result {
                            crate::uart::uart_write_str("RDK:STORAGE:ERROR:CAUSE=");
                            crate::uart::uart_write_hex(error as usize);
                            crate::uart::uart_write_str(" OP=");
                            crate::uart::uart_write_hex(op as usize);
                            crate::uart::uart_write_str(" RECOVERIES=");
                            crate::uart::uart_write_hex(RECOVERIES as usize);
                            crate::uart::uart_write_line("");
                        }
                        // Writes/flushes are never replayed after uncertain completion.
                        reply(&s, if op == OP_READ { 6 } else { 8 }, &header, None);
                        for session in sessions.iter_mut() {
                            session.mask = 0;
                            session.staging.fill(0);
                        }
                        if RECOVERIES < 3 {
                            RECOVERIES += 1;
                            OFFLINE = !crate::drivers::virtio_block::recover();
                        } else {
                            OFFLINE = true;
                        }
                        crate::uart::uart_write_line(if OFFLINE {
                            "RDK:STORAGE:OFFLINE"
                        } else {
                            "RDK:STORAGE:RECOVERED"
                        });
                    }
                    if sessions[slot].pid == 0 {
                        sessions[slot] = Session::EMPTY;
                    }
                } else {
                    return;
                }
            }
            for offset in 0..SLOTS {
                let slot = (NEXT + offset) % SLOTS;
                if !sessions[slot].pending {
                    continue;
                }
                NEXT = (slot + 1) % SLOTS;
                let s = &mut sessions[slot];
                s.pending = false;
                #[cfg(feature = "storage-recovery-selftest")]
                if TRACE_RECOVERY_ENDPOINT == s.endpoint {
                    TRACE_RECOVERY_ENDPOINT = 0;
                    trace_recovery_header("DISPATCHED", &s.bytes[..s.len]);
                }
                let mut header = [0u8; 16];
                let Some(r) = rights(s) else {
                    reply(s, 1, &header, None);
                    return;
                };
                let op = s.bytes[0];
                let chunk = s.bytes[1];
                let stage = op == 4;
                if s.len != if stage { 80 } else { 16 }
                    || chunk > 7
                    || (!stage && op != OP_READ && chunk != 0)
                {
                    #[cfg(feature = "storage-recovery-selftest")]
                    {
                        crate::uart::uart_write_str("RDK:STORAGE:RECOVERY:BAD_SHAPE:LEN=");
                        crate::uart::uart_write_hex(s.len);
                        crate::uart::uart_write_str(" OP=");
                        crate::uart::uart_write_hex(op as usize);
                        crate::uart::uart_write_str(" CHUNK=");
                        crate::uart::uart_write_hex(chunk as usize);
                        crate::uart::uart_write_line("");
                    }
                    reply(s, 2, &header, None);
                    return;
                }
                header.copy_from_slice(&s.bytes[..16]);
                let mut normalized = header;
                normalized[1] = 0;
                if stage {
                    normalized[0] = OP_WRITE;
                }
                let Ok(request) = RequestMessage::decode(&normalized) else {
                    #[cfg(feature = "storage-recovery-selftest")]
                    {
                        crate::uart::uart_write_str("RDK:STORAGE:RECOVERY:BAD_HEADER:");
                        for byte in normalized {
                            crate::uart::uart_write_hex(byte as usize);
                            crate::uart::uart_write_str(",");
                        }
                        crate::uart::uart_write_line("");
                    }
                    reply(s, 2, &header, None);
                    return;
                };
                if request.authorize(r, u64::MAX).is_err() {
                    reply(s, 1, &header, None);
                    return;
                }
                let capacity = crate::drivers::virtio_block::capacity().unwrap_or(0);
                if OFFLINE || capacity == 0 {
                    reply(s, 4, &header, None);
                    return;
                }
                if request.authorize(r, capacity).is_err() {
                    reply(s, 5, &header, None);
                    return;
                }
                if stage {
                    if s.mask != 0 && s.sector != request.sector {
                        s.mask = 0;
                        s.staging.fill(0);
                    }
                    s.sector = request.sector;
                    let start = chunk as usize * 64;
                    s.staging[start..start + 64].copy_from_slice(&s.bytes[16..80]);
                    s.mask |= 1 << chunk;
                    reply(s, 0, &header, None);
                    return;
                }
                let mut data = [0u8; 512];
                if op == OP_WRITE {
                    if s.mask != 255 || s.sector != request.sector {
                        reply(s, 7, &header, None);
                        return;
                    }
                    data = s.staging;
                    s.mask = 0;
                    s.staging.fill(0);
                }
                let kind = match op {
                    OP_READ => 0,
                    OP_WRITE => 1,
                    _ => 4,
                };
                if crate::drivers::virtio_block::begin(kind, request.sector, &mut data).is_err() {
                    reply(s, 6, &header, None);
                    return;
                }
                ACTIVE = Some((slot, op, header));
                #[cfg(feature = "storage-selftest")]
                if !FAULT_INJECTED && op == OP_READ && request.sector == 0 {
                    FAULT_INJECTED = true;
                    crate::drivers::virtio_block::inject_failure();
                }
                return;
            }
        }
    }
    #[cfg(any(feature = "storage-selftest", feature = "storage-recovery-selftest"))]
    pub fn test_write_handle(client: u32) -> u32 {
        let endpoint = unsafe {
            (&*(&raw const SESSIONS))
                .iter()
                .find(|s| s.pid == client)
                .unwrap()
                .endpoint
        };
        proc::proc_get_mut(client)
            .unwrap()
            .handle_table
            .add(proc::Handle {
                id: 0,
                endpoint_id: endpoint,
                owner_pid: client,
                rights: 4 | 8 | 1 | 2,
            })
            .unwrap()
    }
    #[cfg(feature = "storage-recovery-selftest")]
    pub fn recovery_selftest(client: u32) {
        use crate::drivers::virtio_block as disk;
        unsafe {
            let slot = (&*(&raw const SESSIONS))
                .iter()
                .position(|s| s.pid == client)
                .unwrap();
            let endpoint = SESSIONS[slot].endpoint;
            let h = test_write_handle(client);
            fn request(op: u8, sector: u64) -> [u8; 16] {
                let mut b = [0; 16];
                b[0] = op;
                b[8..].copy_from_slice(&sector.to_le_bytes());
                b
            }
            fn drain(ep: u32) -> VecReply {
                let start = unsafe { core::ptr::read_volatile(0x0200_bff8 as *const u64) };
                loop {
                    poll();
                    let mut b = [0u8; 81];
                    match ipc::recv(ep, b.as_mut_ptr(), 81) {
                        Ok(n) => return VecReply { bytes: b, len: n },
                        Err(ipc::IPCError::NoMessages) => {}
                        Err(_) => panic!("recovery reply lost"),
                    }
                    assert!(
                        unsafe { core::ptr::read_volatile(0x0200_bff8 as *const u64) }
                            .wrapping_sub(start)
                            < 40_000_000,
                        "recovery deadline"
                    );
                }
            }
            struct VecReply {
                bytes: [u8; 81],
                len: usize,
            }
            // Require the complete disposable-disk signature before writes.
            let mut guard = [0; 512];
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:GUARD:BEGIN");
            disk::read_sector(0, &mut guard).expect("guard read");
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:GUARD:READ:OK");
            assert_eq!(&guard[..17], b"RDK-BLOCK-TEST-v1");
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:GUARD:SIGNATURE:OK");
            let read = request(OP_READ, 0);
            // Revocation while queued must prevent DMA entirely.
            TRACE_RECOVERY_ENDPOINT = endpoint;
            submit(endpoint, client, h, 15, &read).unwrap();
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:REVOKED_QUEUED:SUBMITTED");
            proc::proc_get_mut(client)
                .unwrap()
                .handle_table
                .remove(h)
                .unwrap();
            let before = disk::submissions();
            let queued_denial = drain(endpoint);
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:REVOKED_QUEUED:DRAINED");
            crate::uart::uart_write_str("RDK:STORAGE:RECOVERY:REVOKED_QUEUED:STATUS=");
            crate::uart::uart_write_hex(queued_denial.bytes[0] as usize);
            crate::uart::uart_write_str(" LEN=");
            crate::uart::uart_write_hex(queued_denial.len);
            crate::uart::uart_write_str(" SUBMISSIONS=");
            crate::uart::uart_write_hex(disk::submissions() as usize);
            crate::uart::uart_write_str(" BEFORE=");
            crate::uart::uart_write_hex(before as usize);
            crate::uart::uart_write_line("");
            assert_eq!(queued_denial.bytes[0], 1);
            assert_eq!(disk::submissions(), before);
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:REVOKED_QUEUED:OK");
            let h = test_write_handle(client);
            // A revoked session must be denied before inspecting malformed
            // payload bytes, and must never submit them to the block device.
            let mut malformed = read;
            malformed[2] = 1;
            TRACE_RECOVERY_ENDPOINT = endpoint;
            submit(endpoint, client, h, 15, &malformed).unwrap();
            proc::proc_get_mut(client)
                .unwrap()
                .handle_table
                .remove(h)
                .unwrap();
            let before = disk::submissions();
            let malformed_denial = drain(endpoint);
            assert_eq!(malformed_denial.bytes[0], 1);
            assert_eq!(disk::submissions(), before);
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:REVOKED_MALFORMED:OK");
            let h = test_write_handle(client);
            // Remove the actual handle after DMA publication, before delivery.
            submit(endpoint, client, h, 15, &read).unwrap();
            poll();
            assert!(ACTIVE.is_some());
            proc::proc_get_mut(client)
                .unwrap()
                .handle_table
                .remove(h)
                .unwrap();
            let denied = drain(endpoint);
            assert_eq!(denied.len, 1);
            assert_eq!(denied.bytes[0], 1);
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:REVOKED_ACTIVE:OK");
            let h = test_write_handle(client);
            let queued = proc::proc_create().unwrap();
            let queued_handle = open(SESSIONS[slot].owner, queued)
                .expect("open queued recovery test session");
            let queued_ep = (&*(&raw const SESSIONS))
                .iter()
                .find(|s| s.pid == queued)
                .unwrap()
                .endpoint;
            assert!(!ipc::close_owned(queued_ep, u32::MAX));
            let before = disk::submissions();
            submit(queued_ep, queued, queued_handle, 13, &read).unwrap();
            client_exit(queued);
            proc::proc_exit(queued);
            poll();
            assert_eq!(disk::submissions(), before);
            assert!(ipc::get_endpoint(queued_ep).is_none());
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:CANCEL_QUEUED:OK");
            // A dead client cannot strand pending work or retain its DMA slot.
            let dead = proc::proc_create().unwrap();
            let dead_handle = open(SESSIONS[slot].owner, dead)
                .expect("open exited recovery test session");
            let dead_slot = (&*(&raw const SESSIONS))
                .iter()
                .position(|s| s.pid == dead)
                .unwrap();
            let dead_ep = SESSIONS[dead_slot].endpoint;
            submit(dead_ep, dead, dead_handle, 13, &read).unwrap();
            poll();
            assert!(ACTIVE.is_some_and(|(i, _, _)| i == dead_slot));
            client_exit(dead);
            proc::proc_exit(dead);
            while ACTIVE.is_some() {
                poll();
            }
            assert_eq!(SESSIONS[dead_slot].endpoint, 0);
            assert!(ipc::get_endpoint(dead_ep).is_none());
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:CLIENT_EXIT:OK");
            // Corrupt observed completion ID exercises the production validator.
            submit(endpoint, client, h, 15, &read).unwrap();
            poll();
            disk::inject_invalid_completion();
            assert_eq!(drain(endpoint).bytes[0], 6);
            assert!(!OFFLINE);
            submit(endpoint, client, h, 15, &read).unwrap();
            assert_eq!(drain(endpoint).len, 81);
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:INVALID_COMPLETION:OK");
            // An invalid DMA length follows the reset path and never exposes
            // shared DMA contents as a successful IPC read.
            let submissions = disk::submissions();
            submit(endpoint, client, h, 15, &read).unwrap();
            poll();
            disk::inject_invalid_completion_len();
            let invalid_len = drain(endpoint);
            assert_eq!(invalid_len.bytes[0], 6);
            assert_eq!(disk::submissions(), submissions + 1);
            assert!(!OFFLINE);
            submit(endpoint, client, h, 15, &read).unwrap();
            assert_eq!(drain(endpoint).len, 81);
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:INVALID_LENGTH:OK");
            // Each independent fault-budget scenario begins at a fresh budget.
            RECOVERIES = 0;
            // Stage one complete sector through IPC; confirm only one write DMA.
            for chunk in 0..8 {
                let mut b = [0u8; 80];
                b[..16].copy_from_slice(&request(4, 2));
                b[1] = chunk;
                for (i, byte) in b[16..].iter_mut().enumerate() {
                    *byte = ((chunk as usize * 64 + i) as u8) ^ 0xa5;
                }
                submit(endpoint, client, h, 15, &b).unwrap();
                assert_eq!(drain(endpoint).bytes[0], 0);
            }
            let write = request(OP_WRITE, 2);
            let before = disk::submissions();
            submit(endpoint, client, h, 15, &write).unwrap();
            poll();
            disk::inject_failure();
            assert_eq!(drain(endpoint).bytes[0], 8);
            assert_eq!(disk::submissions(), before + 1, "write was replayed");
            submit(endpoint, client, h, 15, &write).unwrap();
            assert_eq!(drain(endpoint).bytes[0], 7, "stale staging survived");
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:WRITE_UNCERTAIN:NO_REPLAY:OK");
            // Independent read verifies service usability after reset.
            submit(endpoint, client, h, 15, &read).unwrap();
            assert_eq!(drain(endpoint).len, 81);
            let flush = request(OP_FLUSH, 0);
            let before = disk::submissions();
            submit(endpoint, client, h, 15, &flush).unwrap();
            poll();
            disk::inject_failure();
            assert_eq!(drain(endpoint).bytes[0], 8);
            assert_eq!(disk::submissions(), before + 1);
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:FLUSH_UNCERTAIN:NO_REPLAY:OK");
            // Use last allowed reset; next failure must reach terminal offline.
            submit(endpoint, client, h, 15, &read).unwrap();
            poll();
            disk::inject_failure();
            assert_eq!(drain(endpoint).bytes[0], 6);
            assert_eq!(RECOVERIES, 3);
            assert!(!OFFLINE);
            submit(endpoint, client, h, 15, &read).unwrap();
            poll();
            let peer = (&*(&raw const SESSIONS))
                .iter()
                .find(|s| s.endpoint != 0 && s.pid != client && s.pid != 0)
                .copied()
                .unwrap();
            let peer_handle = proc::proc_get(peer.pid).unwrap().tf.a0 as u32;
            submit(peer.endpoint, peer.pid, peer_handle, 13, &read).unwrap();
            disk::inject_failure();
            assert_eq!(drain(endpoint).bytes[0], 6);
            assert!(OFFLINE);
            assert_eq!(drain(peer.endpoint).bytes[0], 4);
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:DRAIN_OFFLINE:OK");
            let before = disk::submissions();
            submit(endpoint, client, h, 15, &read).unwrap();
            assert_eq!(drain(endpoint).bytes[0], 4);
            assert_eq!(before, disk::submissions());
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:BUDGET_OFFLINE:OK");
            // Test fixture restores a confirmed reset, then simulates its refusal.
            assert!(disk::recover());
            OFFLINE = false;
            RECOVERIES = 0;
            submit(endpoint, client, h, 15, &read).unwrap();
            poll();
            disk::inject_failure();
            disk::refuse_reset(true);
            assert_eq!(drain(endpoint).bytes[0], 6);
            assert!(OFFLINE);
            let before = disk::submissions();
            submit(endpoint, client, h, 15, &read).unwrap();
            assert_eq!(drain(endpoint).bytes[0], 4);
            assert_eq!(
                before,
                disk::submissions(),
                "DMA reused without reset acknowledgement"
            );
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:RESET_REFUSED:OK");
            disk::refuse_reset(false);
            assert!(disk::recover());
            OFFLINE = false;
            RECOVERIES = 0;
            submit(endpoint, client, h, 15, &read).unwrap();
            assert_eq!(drain(endpoint).len, 81);
            #[cfg(feature = "storage-recovery-irq-selftest")]
            {
                assert!(disk::enable_runtime_irq());
                crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:IRQ:ENABLED:OK");
            }
            proc::proc_get_mut(client)
                .unwrap()
                .handle_table
                .remove(h)
                .unwrap();
            crate::uart::uart_write_line("RDK:STORAGE:RECOVERY:SUITE:OK");
        }
    }
}
#[cfg(not(test))]
pub use runtime::*;
