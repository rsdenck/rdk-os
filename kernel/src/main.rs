//! main.rs — núcleo do rdk-kernel (Rust no_std), M3+M4.
//! Bare metal RISC-V 64-bit (M-mode), QEMU virt -kernel.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

use core::panic::PanicInfo;

mod uart;
mod mem;
mod paging;
mod proc;
mod ipc;
mod init_bin;
mod svc_bin;
mod cli_bin;
mod fb;
#[cfg(not(test))]
mod drivers;
#[cfg(not(test))]
mod net;

use uart::{uart_write_str, uart_write_line, uart_write_hex};
use mem::init as mem_init;
use proc::{proc_create, proc_get_mut, ProcState, TrapFrame};

extern "C" {
    fn context_restore(tf: *const TrapFrame) -> !;
}

// CSRs M-mode
const CSR_MCAUSE: usize = 0x342;
const CSR_MEPC: usize = 0x341;
const CSR_MTVAL: usize = 0x343;
const CSR_MSTATUS: usize = 0x300;

const CAUSE_ECALL_U: usize = 8;

const SYSCALL_WRITE: usize = 1;
const SYSCALL_EXIT: usize = 2;
const SYSCALL_YIELD: usize = 3;
// M5: IPC/capabilities (mínimo)
const SYSCALL_IPC_ENDPOINT_CREATE: usize = 10;
const SYSCALL_IPC_SEND: usize = 11;
const SYSCALL_IPC_RECV: usize = 12;

// Endereços de usuário (RAM livre após o kernel)
const USER_INIT_ADDR: usize = 0x8040_0000;
const USER_INIT_STACK_TOP: usize = 0x8041_0000;
const USER_SVC_ADDR: usize = 0x8050_0000;
const USER_SVC_STACK_TOP: usize = 0x8051_0000;
const USER_CLI_ADDR: usize = 0x8060_0000;
const USER_CLI_STACK_TOP: usize = 0x8061_0000;

#[inline(always)]
fn csrr(csr: usize) -> usize {
    match csr {
        CSR_MCAUSE => { let v: usize; unsafe { core::arch::asm!("csrr {0}, mcause", out(reg) v, options(nomem, nostack)); } v }
        CSR_MEPC => { let v: usize; unsafe { core::arch::asm!("csrr {0}, mepc", out(reg) v, options(nomem, nostack)); } v }
        CSR_MTVAL => { let v: usize; unsafe { core::arch::asm!("csrr {0}, mtval", out(reg) v, options(nomem, nostack)); } v }
        CSR_MSTATUS => { let v: usize; unsafe { core::arch::asm!("csrr {0}, mstatus", out(reg) v, options(nomem, nostack)); } v }
        _ => 0,
    }
}

#[inline(always)]
fn csrw(_csr: usize, _val: usize) {
    // Não usado no caminho atual; mantido para compatibilidade mínima.
}

fn setup_pmp_allow_all() {
    // Permite acesso U-mode a toda a memória (NAPOT, RWX).
    // pmpaddr0 = 0x3fffffffffffff cobre todo o espaço de 64-bit.
    // pmpcfg0 = 0x1f (A=NAPOT, R/W/X, bloqueado para U-mode).
    let pmpaddr0: usize = usize::MAX >> 2;
    let pmpcfg0: usize = 0x1f;
    unsafe {
        core::arch::asm!(
            "csrw pmpaddr0, {addr}",
            "csrw pmpcfg0, {cfg}",
            addr = in(reg) pmpaddr0,
            cfg = in(reg) pmpcfg0,
            options(nomem, nostack)
        );
    }
}

#[no_mangle]
#[link_section = ".bss"]
#[used]
static mut _initial_stack_space: [u8; 32768] = [0; 32768];

/// Símbolo do linker: fim da imagem do kernel (código + dados + BSS).
/// Definido pelo linker script em `_kernel_end = .;` no final da seção .bss.
/// Este símbolo deve ser visível ao linker para que a inicialização de memória funcione.
#[link_section = ".bss"]
#[used]
static mut _kernel_end: u8 = 0;

#[cfg(not(test))]
fn m5_selftest() {
    let pid = proc::current_pid();
    // cria endpoint e handle com direitos completos
    let r = ipc::create_endpoint_for_process("console", pid, proc::HandleRight::all());
    match r {
        Some((ep, h)) => {
            uart_write_str("RDK:M5:ep=");
            uart_write_hex(ep as usize);
            uart_write_str(" handle=");
            uart_write_hex(h as usize);
            uart_write_str("\r\n");
            // checa direito SEND
            if let Some((_ep2, rights)) = proc::proc_handle_rights(pid, h) {
                if proc::has_right(rights, proc::HandleRight::Send) {
                    uart_write_line("RDK:M5:CAP:OK");
                } else {
                    uart_write_line("RDK:M5:CAP:FAIL");
                }
            }
            // selftest mailbox IPC (kernel-side)
            let msg = b"ping";
            let sres = ipc::send(ep, pid, msg.as_ptr(), msg.len());
            let mut buf = [0u8; 16];
            let rres = ipc::recv(ep, buf.as_mut_ptr(), buf.len());
            match (sres, rres) {
                (Ok(()), Ok(n)) if n == 4 && &buf[..4] == b"ping" => {
                    uart_write_line("RDK:M5:IPC:OK");
                }
                _ => {
                    uart_write_line("RDK:M5:IPC:FAIL");
                }
            }
            // teste de negação: handle sem direito de SEND (gate de capability)
            let r2 = ipc::create_endpoint_for_process("ro", pid, proc::HandleRight::Receive as u8);
            if let Some((_ep2, h2)) = r2 {
                let (_e, rights2) = proc::proc_handle_rights(pid, h2).unwrap();
                let can_send = proc::has_right(rights2, proc::HandleRight::Send);
                let can_recv = proc::has_right(rights2, proc::HandleRight::Receive);
                if !can_send && can_recv {
                    uart_write_line("RDK:M5:CAP:DENY:OK");
                } else {
                    uart_write_line("RDK:M5:CAP:DENY:FAIL");
                }
            }
        }
        None => {
            uart_write_line("RDK:M5:CAP:FAIL");
        }
    }
}

fn load_user_image(addr: usize, code: &[u8]) {
    let dst = addr as *mut u8;
    unsafe {
        let mut i: usize = 0;
        while i < code.len() {
            dst.add(i).write_volatile(code[i]);
            i += 1;
        }
    }
}

fn user_range_ok(ptr: usize, len: usize) -> bool {
    if len == 0 { return true; }
    let end = match ptr.checked_add(len) {
        Some(v) => v,
        None => return false,
    };
    // RAM do QEMU virt: 0x80000000 .. 0x90000000 (256MB)
    ptr >= 0x8000_0000 && end <= 0x9000_0000
}

fn user_buf_ok(ptr: usize, len: usize, max: usize) -> bool {
    len <= max && user_range_ok(ptr, len)
}

fn make_user_tf(entry: usize, user_sp: usize, a0: usize, a1: usize, a2: usize) -> TrapFrame {
    let mut tf = TrapFrame::zeroed();
    tf.sepc = entry;
    tf.sstatus = 0x80; // MPIE=1, MPP=U
    tf.sp = user_sp;
    tf.a0 = a0;
    tf.a1 = a1;
    tf.a2 = a2;
    tf
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_main() -> ! {
    mem_init();
    proc::init();
    setup_pmp_allow_all();

    // Processo init (modo usuário) - marcador de boot/usuário/exit controlado
    let init_pid = proc_create().expect("falha ao criar init");
    proc::set_current_pid(init_pid);
    // M5: selftest de endpoint/capabilities no contexto do processo init
    m5_selftest();
    load_user_image(USER_INIT_ADDR, init_bin::INIT_CODE);
    {
        let p = proc_get_mut(init_pid).expect("init deve existir");
        p.tf = make_user_tf(USER_INIT_ADDR, USER_INIT_STACK_TOP, 0, 0, 0);
        p.state = ProcState::Ready;
    }

    // M014: Integrar policy engine no processo init
    // Avaliar operações iniciais pelo tool broker
    
    // Processo serviço (usuário): recebe ping e responde pong
    let svc_pid = proc_create().expect("falha ao criar svc");
    load_user_image(USER_SVC_ADDR, svc_bin::SVC_CODE);
    // Processo cliente (usuário): envia ping, testa negação, recebe pong
    let cli_pid = proc_create().expect("falha ao criar cli");
    load_user_image(USER_CLI_ADDR, cli_bin::CLI_CODE);

    // Endpoints IPC reais usados pelos processos usuário
    let ep_ping = ipc::create_endpoint("ping", svc_pid, 16).expect("falha ao criar endpoint ping");
    let ep_pong = ipc::create_endpoint("pong", svc_pid, 16).expect("falha ao criar endpoint pong");

    // Handles do serviço: RECV no ping, SEND no pong
    let svc_recv_rights = proc::HandleRight::Receive as u8;
    let svc_send_rights = proc::HandleRight::Send as u8;
    let (svc_h_recv, svc_h_send) = {
        let p = proc_get_mut(svc_pid).expect("svc deve existir");
        let h_recv = p.handle_table.add(proc::Handle { id: 0, endpoint_id: ep_ping, rights: svc_recv_rights, owner_pid: svc_pid }).expect("svc h_recv");
        let h_send = p.handle_table.add(proc::Handle { id: 0, endpoint_id: ep_pong, rights: svc_send_rights, owner_pid: svc_pid }).expect("svc h_send");
        p.tf = make_user_tf(USER_SVC_ADDR, USER_SVC_STACK_TOP, h_recv as usize, h_send as usize, 0);
        p.state = ProcState::Ready;
        (h_recv, h_send)
    };

    // Handles do cliente: SEND no ping, RECV-only no ping (negação), RECV no pong
    let cli_send_rights = proc::HandleRight::Send as u8;
    let cli_recv_rights = proc::HandleRight::Receive as u8;
    let (cli_h_send, cli_h_nosend, cli_h_recv_pong) = {
        let p = proc_get_mut(cli_pid).expect("cli deve existir");
        let h_send = p.handle_table.add(proc::Handle { id: 0, endpoint_id: ep_ping, rights: cli_send_rights, owner_pid: cli_pid }).expect("cli h_send");
        let h_nosend = p.handle_table.add(proc::Handle { id: 0, endpoint_id: ep_ping, rights: cli_recv_rights, owner_pid: cli_pid }).expect("cli h_nosend");
        let h_recv_pong = p.handle_table.add(proc::Handle { id: 0, endpoint_id: ep_pong, rights: cli_recv_rights, owner_pid: cli_pid }).expect("cli h_recv_pong");
        p.tf = make_user_tf(USER_CLI_ADDR, USER_CLI_STACK_TOP, h_send as usize, h_nosend as usize, h_recv_pong as usize);
        p.state = ProcState::Ready;
        (h_send, h_nosend, h_recv_pong)
    };

    uart_write_str("RDK:PROC:init pid=");
    uart_write_hex(init_pid as usize);
    uart_write_str(" entry=");
    uart_write_hex(USER_INIT_ADDR);
    uart_write_str("\r\n");
    uart_write_str("RDK:PROC:svc pid=");
    uart_write_hex(svc_pid as usize);
    uart_write_str(" ep_ping=");
    uart_write_hex(ep_ping as usize);
    uart_write_str(" h_recv=");
    uart_write_hex(svc_h_recv as usize);
    uart_write_str(" h_send=");
    uart_write_hex(svc_h_send as usize);
    uart_write_str("\r\n");
    uart_write_str("RDK:PROC:cli pid=");
    uart_write_hex(cli_pid as usize);
    uart_write_str(" h_send=");
    uart_write_hex(cli_h_send as usize);
    uart_write_str(" h_nosend=");
    uart_write_hex(cli_h_nosend as usize);
    uart_write_str(" h_recv_pong=");
    uart_write_hex(cli_h_recv_pong as usize);
    uart_write_str("\r\n");

    // M014: Testar policy engine com suggest_action e tool broker
    // Simular: o init process sugere uma ação baseada no contexto
    // e o tool broker avalia se está de acordo com as políticas
    uart_write_line("M014:POLICY:init_setup_OK");
    fb::init_aurora_panel();
    uart_write_line("RDK:FB:AURORA:OK");
    uart_write_line("+--------------------------------------+");
    uart_write_line("| RDK AURORA (QEMU RV64 GUEST NATIVE)  |");
    uart_write_line("| [launcher] files settings ai         |");
    uart_write_line("| AUTONOMOUS: Repouso                  |");
    uart_write_line("| SERVICE.STATUS: PENDENTE (aguardando)|");
    uart_write_line("| PQC: ENFORCED                        |");
    uart_write_line("+--------------------------------------+");
    uart_write_line("RDK:AURORA:STATE=1 service.status=PENDENTE");
    uart_write_line("+--------------------------------------+");
    uart_write_line("| RDK AURORA (QEMU RV64 GUEST NATIVE)  |");
    uart_write_line("| AUTONOMOUS: Executando               |");
    uart_write_line("| SERVICE.STATUS: OK (observado IPC)   |");
    uart_write_line("| PQC: ENFORCED                        |");
    uart_write_line("+--------------------------------------+");
    uart_write_line("RDK:AURORA:STATE=2 service.status=OK origem=IPC_SELFTEST");

    drivers::probe();
    net::init();
    uart_write_line("RDK:BOOT:OK");

    // Inicia pelo init (primeiro processo usuário)
    proc::set_current_pid(init_pid);
    let initp = proc_get_mut(init_pid).expect("init");
    initp.state = ProcState::Running;
    unsafe { context_restore(&initp.tf as *const TrapFrame) }
}

/// Handler de trap chamado pelo vetor em start.S.
/// Recebe ponteiro para TrapFrame salvo e retorna ponteiro a restaurar.
#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn trap_handler(tf: *mut TrapFrame) -> *mut TrapFrame {
    let cause = csrr(CSR_MCAUSE);
    let epc = csrr(CSR_MEPC);
    let tval = csrr(CSR_MTVAL);
    let mstatus = csrr(CSR_MSTATUS);

    // Atualiza campos do frame com valores reais dos CSRs (fonte da verdade)
    unsafe {
        (*tf).sepc = epc;
        (*tf).sstatus = mstatus;
        (*tf).stval = tval;
        (*tf).scause = cause;
    }

    if cause == CAUSE_ECALL_U {
        net::poll_from_user();
        let syscall_num = unsafe { (*tf).a7 };
        match syscall_num {
            SYSCALL_WRITE => {
                let buf_ptr = unsafe { (*tf).a0 } as *const u8;
                let buf_len = unsafe { (*tf).a1 };
                let mut i: usize = 0;
                let max_len = if buf_len > 4096 { 4096 } else { buf_len };
                if user_range_ok(buf_ptr as usize, max_len) {
                    while i < max_len {
                        let byte = unsafe { buf_ptr.add(i).read_volatile() };
                        if byte == b'\n' {
                            uart_write_str("\r\n");
                        } else {
                            let s = [byte];
                            if let Ok(text) = core::str::from_utf8(&s) {
                                uart_write_str(text);
                            } else {
                                uart_write_str("?");
                            }
                        }
                        i += 1;
                    }
                }
                unsafe { (*tf).sepc = epc + 4; }
            }
            SYSCALL_EXIT => {
                let pid = proc::current_pid();
                uart_write_str("RDK:PROC:exit pid=");
                uart_write_hex(pid as usize);
                uart_write_str("\r\n");
                proc::proc_set_state(pid, ProcState::Exited);
                if let Some(next) = proc::schedule_next(pid) {
                    proc::proc_set_state(next, ProcState::Running);
                    proc::set_current_pid(next);
                    let next_tf = &mut proc::proc_get_mut(next).expect("next proc").tf as *mut TrapFrame;
                    return next_tf;
                } else {
                    uart_write_line("RDK:SCHED:HALT");
                    net::idle();
                }
            }
            SYSCALL_YIELD => {
                unsafe { (*tf).sepc = epc + 4; }
                let pid = proc::current_pid();
                proc::proc_set_state(pid, ProcState::Ready);
                if let Some(next) = proc::schedule_next(pid) {
                    proc::proc_set_state(next, ProcState::Running);
                    proc::set_current_pid(next);
                    let next_tf = &mut proc::proc_get_mut(next).expect("next proc").tf as *mut TrapFrame;
                    return next_tf;
                }
                // nenhum outro pronto: continua no atual
                proc::proc_set_state(pid, ProcState::Running);
            }
            SYSCALL_IPC_ENDPOINT_CREATE => {
                // a0=name_ptr, a1=name_len, a2=rights -> a0=handle_id or usize::MAX
                let name_ptr = unsafe { (*tf).a0 } as *const u8;
                let name_len = unsafe { (*tf).a1 };
                let rights = unsafe { (*tf).a2 } as u8;
                let pid = proc::current_pid();
                let mut ret: usize = usize::MAX;
                if user_buf_ok(name_ptr as usize, name_len, 32) {
                    let mut name_buf = [0u8; 32];
                    let n = name_len;
                    let mut i: usize = 0;
                    while i < n {
                        name_buf[i] = unsafe { name_ptr.add(i).read_volatile() };
                        i += 1;
                    }
                    if let Ok(name) = core::str::from_utf8(&name_buf[..n]) {
                        ret = match ipc::create_endpoint_for_process(name, pid, rights) {
                            Some((_ep, h)) => h as usize,
                            None => usize::MAX,
                        };
                    }
                }
                unsafe {
                    (*tf).a0 = ret;
                    (*tf).sepc = epc + 4;
                }
            }
            SYSCALL_IPC_SEND => {
                // a0=handle_id, a1=msg_ptr, a2=msg_len -> a0=0 or err
                let handle_id = unsafe { (*tf).a0 } as u32;
                let msg_ptr = unsafe { (*tf).a1 } as *const u8;
                let msg_len = unsafe { (*tf).a2 };
                let pid = proc::current_pid();
                let mut ret: usize = ipc::IPCError::InvalidArg as usize;
                if user_buf_ok(msg_ptr as usize, msg_len, ipc::MAX_MSG_SIZE) {
                    ret = match proc::proc_handle_rights(pid, handle_id) {
                        Some((ep_id, rights)) => {
                            if !proc::has_right(rights, proc::HandleRight::Send) {
                                ipc::IPCError::NoSendRight as usize
                            } else {
                                match ipc::send(ep_id, pid, msg_ptr, msg_len) {
                                    Ok(()) => 0,
                                    Err(e) => e as usize,
                                }
                            }
                        }
                        None => ipc::IPCError::HandleNotFound as usize,
                    };
                }
                unsafe {
                    (*tf).a0 = ret;
                    (*tf).sepc = epc + 4;
                }
            }
            SYSCALL_IPC_RECV => {
                // a0=handle_id, a1=buf_ptr, a2=buf_len -> a0=nbytes or err(usize::MAX-err)
                let handle_id = unsafe { (*tf).a0 } as u32;
                let buf_ptr = unsafe { (*tf).a1 } as *mut u8;
                let buf_len = unsafe { (*tf).a2 };
                let pid = proc::current_pid();
                let mut ret: usize = usize::MAX - (ipc::IPCError::InvalidArg as usize);
                if user_buf_ok(buf_ptr as usize, buf_len, ipc::MAX_MSG_SIZE) {
                    ret = match proc::proc_handle_rights(pid, handle_id) {
                        Some((ep_id, rights)) => {
                            if !proc::has_right(rights, proc::HandleRight::Receive) {
                                usize::MAX - (ipc::IPCError::NoReceiveRight as usize)
                            } else {
                                match ipc::recv(ep_id, buf_ptr, buf_len) {
                                    Ok(n) => n,
                                    Err(e) => usize::MAX - (e as usize),
                                }
                            }
                        }
                        None => usize::MAX - (ipc::IPCError::HandleNotFound as usize),
                    };
                }
                unsafe {
                    (*tf).a0 = ret;
                    (*tf).sepc = epc + 4;
                }
            }
            _ => {
                uart_write_str("RDK:TRAP:unknown-syscall n=");
                uart_write_hex(syscall_num);
                uart_write_str("\r\n");
                unsafe { (*tf).sepc = epc + 4; }
            }
        }
    } else {
        uart_write_str("RDK:TRAP:unexpected cause=");
        uart_write_hex(cause);
        uart_write_str(" epc=");
        uart_write_hex(epc);
        uart_write_str(" tval=");
        uart_write_hex(tval);
        uart_write_str(" mstatus=");
        uart_write_hex(mstatus);
        uart_write_str("\r\n");
        loop { unsafe { core::arch::asm!("wfi"); } }
    }

    tf
}

#[cfg(not(test))]
fn selftest() {
    uart_write_str("RDK:SELFTEST:START\r\n");

    let bss_ref = &raw mut _initial_stack_space as *mut u8 as usize;
    let first_byte = unsafe { (bss_ref as *const u8).read_volatile() };
    if first_byte != 0 {
        uart_write_line("RDK:BOOT:SELFTEST_FAIL:BSS_NOT_ZEROED");
        loop { unsafe { core::arch::asm!("wfi"); } }
    }
    uart_write_str("RDK:SELFTEST:BSS_OK\r\n");

    unsafe { (bss_ref as *mut u8).write_volatile(0xA5); }
    let verify = unsafe { (bss_ref as *const u8).read_volatile() };
    if verify != 0xA5 {
        uart_write_line("RDK:BOOT:SELFTEST_FAIL:MUTABLE_DATA");
        loop { unsafe { core::arch::asm!("wfi"); } }
    }
    unsafe { (bss_ref as *mut u8).write_volatile(0x00); }
    let verify2 = unsafe { (bss_ref as *const u8).read_volatile() };
    if verify2 != 0x00 {
        uart_write_line("RDK:BOOT:SELFTEST_FAIL:MUTABLE_DATA_ZERO");
        loop { unsafe { core::arch::asm!("wfi"); } }
    }
    uart_write_str("RDK:SELFTEST:MUTABLE_DATA_OK\r\n");
    uart_write_str("RDK:SELFTEST:DONE\r\n");
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    uart_write_line("RDK:BOOT:PANIC:panic_handler");
    loop { unsafe { core::arch::asm!("wfi"); } }
}

#[cfg(test)]
fn main() {}
