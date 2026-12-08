//! ipc.rs — Comunicação entre Processos (Marco 4/5).
//!
//! Define os tipos e contratos básicos para IPC.
//! A implementação completa será adicionada nos marcos subsequentes.

use crate::proc::{Handle, HandleTable, HandleRight, Process};
use core::sync::atomic::{AtomicU32, Ordering};

// ---------------------------------------------------------------------------
// Direitos de Handle
// ---------------------------------------------------------------------------

pub fn has_right(rights: u8, right: HandleRight) -> bool {
    rights & right as u8 != 0
}

// ---------------------------------------------------------------------------
// Endpoint IPC
// ---------------------------------------------------------------------------

/// Um endpoint IPC com nome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub id: u32,
    pub name: [u8; 32],
    pub owner_pid: u32,
}

/// Número máximo de endpoints.
const MAX_ENDPOINTS: usize = 256;

/// Registro global de endpoints.
static mut ENDPOINTS: [Option<Endpoint>; MAX_ENDPOINTS] = [const { None }; MAX_ENDPOINTS];
static mut NEXT_ENDPOINT_ID: u32 = 1;

/// Cria um novo endpoint IPC.
pub fn create_endpoint(name: &str, owner_pid: u32, max_queue_size: usize) -> Option<u32> {
    unsafe {
        for i in 0..MAX_ENDPOINTS {
            if ENDPOINTS[i].is_none() {
                let name_bytes = name.as_bytes();
                let name_len = name_bytes.len().min(32);
                let mut name_array = [0u8; 32];
                name_array[..name_len].copy_from_slice(&name_bytes[..name_len]);

                ENDPOINTS[i] = Some(Endpoint {
                    id: NEXT_ENDPOINT_ID,
                    name: name_array,
                    owner_pid,
                });

                let id = NEXT_ENDPOINT_ID;
                NEXT_ENDPOINT_ID += 1;
                return Some(id);
            }
        }
        None
    }
}

/// Encontra um endpoint por nome.
pub fn find_endpoint_by_name(name: &str) -> Option<Endpoint> {
    unsafe {
        ENDPOINTS.iter().find_map(|e| {
            if let Some(ep) = e {
                let ep_name = core::str::from_utf8(&ep.name).unwrap_or("");
                if ep_name == name {
                    Some(ep.clone())
                } else {
                    None
                }
            } else {
                None
            }
        })
    }
}

/// Encontra um endpoint por ID.
pub fn get_endpoint(id: u32) -> Option<Endpoint> {
    unsafe {
        for i in 0..MAX_ENDPOINTS {
            if let Some(ep) = &ENDPOINTS[i] {
                if ep.id == id {
                    return Some(ep.clone());
                }
            }
        }
        None
    }
}

/// Cria endpoint e concede handle ao processo dono com os direitos informados.
pub fn create_endpoint_for_process(name: &str, owner_pid: u32, rights: u8) -> Option<(u32, u32)> {
    let endpoint_id = create_endpoint(name, owner_pid, 16)?;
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

// ---------------------------------------------------------------------------
// Erros de IPC
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IPCError {
    EndpointNotFound,
    ProcessNotFound,
    HandleNotFound,
    NoSendRight,
    NoReceiveRight,
    NoDelegateRight,
    NoRevokeRight,
    MessageTooLarge,
    QueueFull,
    NoMessages,
}

// ---------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_find_endpoint() {
        proc::init();
        let pid = proc::proc_create().unwrap();

        let ep_id = create_endpoint("test_endpoint", pid, 10).unwrap();
        let ep = get_endpoint(ep_id).unwrap();
        assert_eq!(ep.id, ep_id);
        assert_eq!(ep.owner_pid, pid);
    }

    #[test]
    fn test_find_endpoint_by_name() {
        proc::init();
        let pid = proc::proc_create().unwrap();

        create_endpoint("my_endpoint", pid, 10).unwrap();
        let ep = find_endpoint_by_name("my_endpoint").unwrap();
        assert_eq!(ep.name, [b'm', b'y', b'_', b'e', b'n', b'd', b'p', b'o', b'i', b'n', b't', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
}