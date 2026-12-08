//! ipc.rs — Comunicação entre Processos (Marco 5).
//!
//! Endpoints IPC mínimos com mailbox (1 mensagem por endpoint) e validação
//! de capabilities via handles.

use crate::proc::HandleRight;

// ---------------------------------------------------------------------------
// Direitos de Handle
// ---------------------------------------------------------------------------

pub fn has_right(rights: u8, right: HandleRight) -> bool {
    rights & right as u8 != 0
}

// ---------------------------------------------------------------------------
// Endpoint IPC
// ---------------------------------------------------------------------------

pub const MAX_MSG_SIZE: usize = 128;

/// Um endpoint IPC com nome e mailbox simples (single-slot).
#[derive(Clone, Copy)]
pub struct Endpoint {
    pub id: u32,
    pub name: [u8; 32],
    pub owner_pid: u32,
    pub used: bool,
    pub has_msg: bool,
    pub msg_len: usize,
    pub msg: [u8; MAX_MSG_SIZE],
    pub sender_pid: u32,
}

impl Endpoint {
    pub const fn empty() -> Self {
        Endpoint {
            id: 0,
            name: [0u8; 32],
            owner_pid: 0,
            used: false,
            has_msg: false,
            msg_len: 0,
            msg: [0u8; MAX_MSG_SIZE],
            sender_pid: 0,
        }
    }
}

/// Número máximo de endpoints.
const MAX_ENDPOINTS: usize = 64;

/// Registro global de endpoints.
static mut ENDPOINTS: [Endpoint; MAX_ENDPOINTS] = [Endpoint::empty(); MAX_ENDPOINTS];
static mut NEXT_ENDPOINT_ID: u32 = 1;

fn name_eq(stored: &[u8; 32], name: &[u8]) -> bool {
    let mut i = 0usize;
    let n = if name.len() > 32 { 32 } else { name.len() };
    while i < n {
        if stored[i] != name[i] { return false; }
        i += 1;
    }
    // remaining stored bytes must be zero
    while i < 32 {
        if stored[i] != 0 { return false; }
        i += 1;
    }
    true
}

/// Cria um novo endpoint IPC.
pub fn create_endpoint(name: &str, owner_pid: u32, _max_queue_size: usize) -> Option<u32> {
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
                    has_msg: false,
                    msg_len: 0,
                    msg: [0u8; MAX_MSG_SIZE],
                    sender_pid: 0,
                };
                let id = NEXT_ENDPOINT_ID;
                NEXT_ENDPOINT_ID += 1;
                return Some(id);
            }
        }
        None
    }
}

/// Encontra um endpoint por nome.
pub fn find_endpoint_by_name(name: &str) -> Option<u32> {
    let bytes = name.as_bytes();
    unsafe {
        let mut i = 0usize;
        while i < MAX_ENDPOINTS {
            if ENDPOINTS[i].used && name_eq(&ENDPOINTS[i].name, bytes) {
                return Some(ENDPOINTS[i].id);
            }
            i += 1;
        }
    }
    None
}

/// Encontra um endpoint por ID.
pub fn get_endpoint(id: u32) -> Option<Endpoint> {
    unsafe {
        let mut i = 0usize;
        while i < MAX_ENDPOINTS {
            if ENDPOINTS[i].used && ENDPOINTS[i].id == id {
                return Some(ENDPOINTS[i]);
            }
            i += 1;
        }
    }
    None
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

/// Cria endpoint e concede handle ao processo dono com os direitos informados.
pub fn create_endpoint_for_process(name: &str, owner_pid: u32, rights: u8) -> Option<(u32, u32)> {
    let endpoint_id = create_endpoint(name, owner_pid, 1)?;
    let proc_ref = crate::proc::proc_get_mut(owner_pid)?;
    let handle = crate::proc::Handle {
        id: 0,
        endpoint_id,
        rights,
        owner_pid,
    };
    let handle_id = proc_ref.handle_table.add(handle)?;
    Some((endpoint_id, handle_id))
}

/// Envia mensagem para endpoint (mailbox single-slot).
pub fn send(endpoint_id: u32, sender_pid: u32, buf: *const u8, len: usize) -> Result<(), IPCError> {
    let idx = endpoint_index(endpoint_id).ok_or(IPCError::EndpointNotFound)?;
    unsafe {
        if ENDPOINTS[idx].has_msg {
            return Err(IPCError::QueueFull);
        }
        let n = if len > MAX_MSG_SIZE { MAX_MSG_SIZE } else { len };
        let mut i = 0usize;
        while i < n {
            ENDPOINTS[idx].msg[i] = buf.add(i).read_volatile();
            i += 1;
        }
        ENDPOINTS[idx].msg_len = n;
        ENDPOINTS[idx].sender_pid = sender_pid;
        ENDPOINTS[idx].has_msg = true;
    }
    Ok(())
}

/// Recebe mensagem do endpoint (mailbox single-slot).
pub fn recv(endpoint_id: u32, buf: *mut u8, buf_len: usize) -> Result<usize, IPCError> {
    let idx = endpoint_index(endpoint_id).ok_or(IPCError::EndpointNotFound)?;
    unsafe {
        if !ENDPOINTS[idx].has_msg {
            return Err(IPCError::NoMessages);
        }
        let n = if ENDPOINTS[idx].msg_len > buf_len { buf_len } else { ENDPOINTS[idx].msg_len };
        let mut i = 0usize;
        while i < n {
            buf.add(i).write_volatile(ENDPOINTS[idx].msg[i]);
            i += 1;
        }
        ENDPOINTS[idx].has_msg = false;
        ENDPOINTS[idx].msg_len = 0;
        ENDPOINTS[idx].sender_pid = 0;
        Ok(n)
    }
}

// ---------------------------------------------------------------------------
// Erros de IPC
// ---------------------------------------------------------------------------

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
}
