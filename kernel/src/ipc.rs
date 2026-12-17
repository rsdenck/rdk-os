//! ipc.rs — Comunicação entre Processos (Marco 5).
//!
//! Endpoints IPC com mailbox em fila (ring buffer pequeno) e validação
//! de capabilities via handles.

use crate::proc::HandleRight;

pub fn has_right(rights: u8, right: HandleRight) -> bool {
    rights & right as u8 != 0
}

pub const MAX_MSG_SIZE: usize = 128;
pub const QUEUE_SLOTS: usize = 4;

#[derive(Clone, Copy)]
pub struct MessageSlot {
    pub used: bool,
    pub len: usize,
    pub sender_pid: u32,
    pub data: [u8; MAX_MSG_SIZE],
}

impl MessageSlot {
    pub const fn empty() -> Self {
        Self { used: false, len: 0, sender_pid: 0, data: [0u8; MAX_MSG_SIZE] }
    }
}

/// Um endpoint IPC com fila ring buffer (multi-slot).
#[derive(Clone, Copy)]
pub struct Endpoint {
    pub id: u32,
    pub name: [u8; 32],
    pub owner_pid: u32,
    pub used: bool,
    pub capacity: usize,
    pub head: usize,
    pub tail: usize,
    pub count: usize,
    pub slots: [MessageSlot; QUEUE_SLOTS],
}

impl Endpoint {
    pub const fn empty() -> Self {
        Endpoint {
            id: 0,
            name: [0u8; 32],
            owner_pid: 0,
            used: false,
            capacity: 0,
            head: 0,
            tail: 0,
            count: 0,
            slots: [MessageSlot::empty(); QUEUE_SLOTS],
        }
    }
}

pub const MAX_ENDPOINTS: usize = 64;

static mut ENDPOINTS: [Endpoint; MAX_ENDPOINTS] = [Endpoint::empty(); MAX_ENDPOINTS];
static mut NEXT_ENDPOINT_ID: u32 = 1;
static mut WAIT_WAKE_PROOF: u8 = 0;

/// Record an actual blocking receive for the QEMU wait/wake regression proof.
pub fn note_blocked_receive() {
    unsafe {
        if WAIT_WAKE_PROOF == 0 {
            WAIT_WAKE_PROOF = 1;
            crate::uart::uart_write_line("RDK:M006:IPC:WAIT:OK");
        }
    }
}

fn name_eq(stored: &[u8; 32], name: &[u8]) -> bool {
    let mut i = 0usize;
    let n = if name.len() > 32 { 32 } else { name.len() };
    while i < n {
        if stored[i] != name[i] { return false; }
        i += 1;
    }
    while i < 32 {
        if stored[i] != 0 { return false; }
        i += 1;
    }
    true
}

pub fn create_endpoint(name: &str, owner_pid: u32, max_queue_size: usize) -> Option<u32> {
    if max_queue_size == 0 {
        return None;
    }
    let capacity = max_queue_size.min(QUEUE_SLOTS);
    unsafe {
        for i in 0..MAX_ENDPOINTS {
            if !ENDPOINTS[i].used {
                let name_bytes = name.as_bytes();
                let name_len = if name_bytes.len() > 32 { 32 } else { name_bytes.len() };
                let mut name_array = [0u8; 32];
                let mut j = 0usize;
                while j < name_len {
                    name_array[j] = name_bytes[j];
                    j += 1;
                }
                ENDPOINTS[i] = Endpoint {
                    id: NEXT_ENDPOINT_ID,
                    name: name_array,
                    owner_pid,
                    used: true,
                    capacity,
                    head: 0,
                    tail: 0,
                    count: 0,
                    slots: [MessageSlot::empty(); QUEUE_SLOTS],
                };
                let id = NEXT_ENDPOINT_ID;
                NEXT_ENDPOINT_ID += 1;
                return Some(id);
            }
        }
        None
    }
}

pub fn find_endpoint_by_name(name: &str) -> Option<u32> {
    let bytes = name.as_bytes();
    unsafe {
        let mut i = 0usize;
        while i < MAX_ENDPOINTS {
            if ENDPOINTS[i].used && ENDPOINTS[i].owner_pid != 0 && name_eq(&ENDPOINTS[i].name, bytes) {
                return Some(ENDPOINTS[i].id);
            }
            i += 1;
        }
    }
    None
}

#[cfg(feature = "storage-session-selftest")]
pub fn used_endpoint_count() -> usize {
    // The boot selftest runs on the sole hart with interrupts disabled.
    let endpoints = &raw const ENDPOINTS;
    unsafe { (*endpoints).iter().filter(|endpoint| endpoint.used).count() }
}

pub fn get_endpoint(id: u32) -> Option<Endpoint> {
    unsafe {
        let mut i = 0usize;
        while i < MAX_ENDPOINTS {
            if ENDPOINTS[i].used && ENDPOINTS[i].id == id {
                return Some(ENDPOINTS[i]); // retorna cópia (snapshot) do endpoint
            }
            i += 1;
        }
    }
    None
}

/// Retorna referência mutável ao endpoint pelo ID (acesso direto, sem cópia).
/// Útil para atualizar campos do endpoint (head/tail/count/slots) in place.
pub fn get_endpoint_mut(id: u32) -> Option<&'static mut Endpoint> {
    unsafe {
        let idx = endpoint_index(id)?;
        Some(&mut ENDPOINTS[idx])
    }
}

fn endpoint_index(id: u32) -> Option<usize> {
    unsafe {
        let mut i = 0usize;
        while i < MAX_ENDPOINTS {
            if ENDPOINTS[i].used && ENDPOINTS[i].id == id {
                return Some(i);
            }
            i += 1;
        }
    }
    None
}

pub fn create_endpoint_for_process(name: &str, owner_pid: u32, rights: u8) -> Option<(u32, u32)> {
    create_endpoint_for_process_with_capacity(name, owner_pid, rights, 1)
}

pub fn create_endpoint_for_process_with_capacity(
    name: &str,
    owner_pid: u32,
    rights: u8,
    capacity: usize,
) -> Option<(u32, u32)> {
    let proc_ref = crate::proc::proc_get_mut(owner_pid)?;
    let endpoint_id = create_endpoint(name, owner_pid, capacity)?;
    let handle = crate::proc::Handle {
        id: 0,
        endpoint_id,
        rights,
        owner_pid,
    };
    match proc_ref.handle_table.add(handle) {
        Some(handle_id) => Some((endpoint_id, handle_id)),
        None => {
            let index = endpoint_index(endpoint_id).expect("new endpoint");
            unsafe { ENDPOINTS[index] = Endpoint::empty() };
            None
        }
    }
}

/// Retire endpoints owned by the exiting process. Existing receivers may drain
/// queued messages. Orphaned entries are freed once the last handle is gone.
pub fn owner_exited(pid: u32) {
    for index in 0..MAX_ENDPOINTS {
        let endpoint = unsafe { &mut ENDPOINTS[index] };
        if !endpoint.used {
            continue;
        }

        if endpoint.owner_pid == pid {
            endpoint.owner_pid = 0;
            crate::proc::wake_endpoint_waiters(endpoint.id);
        }
    }
    collect_orphans();
}

/// Free endpoints whose owner exited and whose last capability was removed.
pub fn collect_orphans() {
    for index in 0..MAX_ENDPOINTS {
        let endpoint = unsafe { &mut ENDPOINTS[index] };
        if endpoint.used
            && endpoint.owner_pid == 0
            && !crate::proc::endpoint_has_handles(endpoint.id)
            && !crate::service::retains_endpoint(endpoint.id)
        {
            *endpoint = Endpoint::empty();
        }
    }
}

/// Reattach an orphaned endpoint to a restarted service without changing its
/// stable endpoint ID or invalidating clients' existing handles.
pub fn owner_restarted(endpoint_id: u32, new_owner_pid: u32) -> bool {
    let Some(index) = endpoint_index(endpoint_id) else { return false };
    unsafe {
        let endpoint = &mut ENDPOINTS[index];
        if endpoint.owner_pid != 0 || new_owner_pid == 0 {
            return false;
        }
        endpoint.owner_pid = new_owner_pid;
    }
    true
}

/// Envia mensagem para endpoint (fila ring buffer).
pub fn send(endpoint_id: u32, sender_pid: u32, buf: *const u8, len: usize) -> Result<(), IPCError> {
    let idx = endpoint_index(endpoint_id).ok_or(IPCError::EndpointNotFound)?;
    unsafe {
        let ep = &mut ENDPOINTS[idx];
        if ep.owner_pid == 0 {
            return Err(IPCError::EndpointClosed);
        }
        if ep.count >= ep.capacity {
            return Err(IPCError::QueueFull);
        }
        let n = if len > MAX_MSG_SIZE { MAX_MSG_SIZE } else { len };
        let slot = &mut ep.slots[ep.tail];
        let mut i = 0usize;
        while i < n {
            slot.data[i] = buf.add(i).read_volatile();
            i += 1;
        }
        slot.len = n;
        slot.sender_pid = sender_pid;
        slot.used = true;
        ep.tail = (ep.tail + 1) % ep.capacity;
        ep.count += 1;
    }
    if crate::proc::wake_one_endpoint_waiter(endpoint_id) {
        let should_report = unsafe {
            if WAIT_WAKE_PROOF == 1 {
                WAIT_WAKE_PROOF = 2;
                true
            } else {
                false
            }
        };
        if should_report {
            crate::uart::uart_write_line("RDK:M006:IPC:WAKE:OK");
        }
    }
    Ok(())
}

/// Recebe mensagem do endpoint (fila ring buffer).
pub fn recv(endpoint_id: u32, buf: *mut u8, buf_len: usize) -> Result<usize, IPCError> {
    let idx = endpoint_index(endpoint_id).ok_or(IPCError::EndpointNotFound)?;
    unsafe {
        let ep = &mut ENDPOINTS[idx];
        if ep.count == 0 {
            return Err(if ep.owner_pid == 0 {
                IPCError::EndpointClosed
            } else {
                IPCError::NoMessages
            });
        }
        let slot = &mut ep.slots[ep.head];
        let n = if slot.len > buf_len { buf_len } else { slot.len };
        let mut i = 0usize;
        while i < n {
            buf.add(i).write_volatile(slot.data[i]);
            i += 1;
        }
        let out = n;
        slot.used = false;
        slot.len = 0;
        slot.sender_pid = 0;
        ep.head = (ep.head + 1) % ep.capacity;
        ep.count -= 1;
        Ok(out)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum IPCError {
    EndpointNotFound = 1,
    ProcessNotFound = 2,
    HandleNotFound = 3,
    NoSendRight = 4,
    NoReceiveRight = 5,
    NoDelegateRight = 6,
    NoRevokeRight = 7,
    MessageTooLarge = 8,
    QueueFull = 9,
    NoMessages = 10,
    InvalidArg = 11,
    EndpointClosed = 12,
}

/// Close one kernel-owned endpoint while preserving unrelated owner endpoints.
pub(crate) fn close_owned(endpoint_id: u32, owner: u32) -> bool {
    let Some(index)=endpoint_index(endpoint_id) else {return false;};
    unsafe {
        if ENDPOINTS[index].owner_pid!=owner {return false;}
        ENDPOINTS[index].owner_pid=0;
    }
    crate::proc::wake_endpoint_waiters(endpoint_id);
    collect_orphans();
    true
}
