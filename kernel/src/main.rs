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

// Endereço onde o init de usuário será carregado (RAM livre após o kernel)
const USER_INIT_ADDR: usize = 0x8040_0000;
const USER_STACK_TOP: usize = 0x8041_0000;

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
    let pmpaddr0: usize = usize::MAX >> 2;
    unsafe {
        core::arch::asm!(
            "csrw pmpaddr0, {addr}",
            "li t0, 0x1f",
            "csrw pmpcfg0, t0",
            addr = in(reg) pmpaddr0,
            out("t0") _,
            options(nomem, nostack)
        );
    }
}

#[no_mangle]
#[link_section = ".bss"]
#[used]
static mut _initial_stack_space: [u8; 32768] = [0; 32768];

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

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_main() -> ! {
    mem_init();
    proc::init();

    // Configura PMP para que modo usuário possa acessar RAM.
    setup_pmp_allow_all();

    // Cria processo init
    let pid = proc_create().expect("falha ao criar init");
    proc::set_current_pid(pid);
    // M5: selftest de endpoint/capabilities no contexto do processo init
    m5_selftest();
    let proc_ref = proc_get_mut(pid).expect("init deve existir");

    // Copia código do init para endereço de usuário
    let src = init_bin::INIT_CODE.as_ptr();
    let dst = USER_INIT_ADDR as *mut u8;
    unsafe {
        for i in 0..init_bin::INIT_CODE_LEN {
            dst.add(i).write_volatile(src.add(i).read_volatile());
        }
    }

    // Configura TrapFrame inicial do init
    let mut tf = TrapFrame::zeroed();
    tf.sepc = USER_INIT_ADDR;     // mepc (reaproveitamos campo)
    tf.sstatus = 0x80;            // mstatus: MPIE=1, MPP=U-mode(0)
    tf.sp = USER_STACK_TOP;
    proc_ref.tf = tf;
    proc_ref.state = ProcState::Running;
    proc::set_current_pid(pid);

    uart_write_str("RDK:PROC:init pid=");
    uart_write_hex(pid as usize);
    uart_write_str(" entry=");
    uart_write_hex(USER_INIT_ADDR);
    uart_write_str("\r\n");
    uart_write_line("RDK:BOOT:OK");

    unsafe { context_restore(&proc_ref.tf as *const TrapFrame) }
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
        let syscall_num = unsafe { (*tf).a7 };
        match syscall_num {
            SYSCALL_WRITE => {
                let buf_ptr = unsafe { (*tf).a0 } as *const u8;
                let buf_len = unsafe { (*tf).a1 };
                let mut i: usize = 0;
                while i < buf_len {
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
                unsafe { (*tf).sepc = epc + 4; }
            }
            SYSCALL_EXIT => {
                uart_write_str("RDK:PROC:exit\r\n");
                // Sem scheduler: encerra em WFI.
                loop { unsafe { core::arch::asm!("wfi"); } }
            }
            SYSCALL_YIELD => {
                unsafe { (*tf).sepc = epc + 4; }
            }
            SYSCALL_IPC_ENDPOINT_CREATE => {
                // a0=name_ptr, a1=name_len, a2=rights -> a0=handle_id or usize::MAX
                let name_ptr = unsafe { (*tf).a0 } as *const u8;
                let name_len = unsafe { (*tf).a1 };
                let rights = unsafe { (*tf).a2 } as u8;
                let pid = proc::current_pid();
                let mut name_buf = [0u8; 32];
                let n = if name_len > 32 { 32 } else { name_len };
                let mut i: usize = 0;
                while i < n {
                    name_buf[i] = unsafe { name_ptr.add(i).read_volatile() };
                    i += 1;
                }
                let name = core::str::from_utf8(&name_buf[..n]).unwrap_or("");
                let ret = match ipc::create_endpoint_for_process(name, pid, rights) {
                    Some((_ep, h)) => h as usize,
                    None => usize::MAX,
                };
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
                let mut ret: usize = 0;
                match proc::proc_handle_rights(pid, handle_id) {
                    Some((ep_id, rights)) => {
                        if !proc::has_right(rights, proc::HandleRight::Send) {
                            ret = ipc::IPCError::NoSendRight as usize;
                        } else {
                            match ipc::send(ep_id, pid, msg_ptr, msg_len) {
                                Ok(()) => ret = 0,
                                Err(e) => ret = e as usize,
                            }
                        }
                    }
                    None => ret = ipc::IPCError::HandleNotFound as usize,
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
                let ret: usize;
                match proc::proc_handle_rights(pid, handle_id) {
                    Some((ep_id, rights)) => {
                        if !proc::has_right(rights, proc::HandleRight::Receive) {
                            ret = usize::MAX - (ipc::IPCError::NoReceiveRight as usize);
                        } else {
                            match ipc::recv(ep_id, buf_ptr, buf_len) {
                                Ok(n) => ret = n,
                                Err(e) => ret = usize::MAX - (e as usize),
                            }
                        }
                    }
                    None => ret = usize::MAX - (ipc::IPCError::HandleNotFound as usize),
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
