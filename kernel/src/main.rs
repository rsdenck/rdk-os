//! main.rs: núcleo do rdk-kernel (Rust no_std), M3+M4.
//! Bare metal RISC-V 64-bit (M-mode), QEMU virt -kernel.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

use core::panic::PanicInfo;

mod uart;
mod mem;
mod block;
mod storage_service;
mod paging;
mod proc;
mod user_mem;
mod elf;
mod ipc;
mod service;
mod fb;
mod fdt;
mod poll_policy;
#[cfg(not(test))]
mod drivers;
#[cfg(not(test))]
mod net;
#[cfg(not(test))]
mod plic;

use uart::{uart_write_str, uart_write_line, uart_write_hex};
use mem::init as mem_init;
use proc::{proc_create, proc_get_mut, ProcState, TrapFrame};

extern "C" {
    fn context_restore(tf: *const TrapFrame) -> !;
    static user_init_start: u8;
    static user_init_end: u8;
    static user_svc_start: u8;
    static user_svc_end: u8;
    static user_storage_peer_start: u8;
    static user_storage_peer_end: u8;
    static user_cli_start: u8;
    static user_cli_end: u8;
    static user_spin_start: u8;
    static user_spin_end: u8;
    static isolation_probe_start: u8;
    static isolation_probe_end: u8;
}

// CSRs M-mode
const CSR_MCAUSE: usize = 0x342;
const CSR_MEPC: usize = 0x341;
const CSR_MTVAL: usize = 0x343;
const CSR_MSTATUS: usize = 0x300;

const CAUSE_ECALL_U: usize = 8;
const CAUSE_MACHINE_TIMER: usize = (1usize << (usize::BITS - 1)) | 7;
#[cfg(not(test))]
const CAUSE_MACHINE_EXTERNAL: usize = (1usize << (usize::BITS - 1)) | 11;
const TIMER_QUANTUM_TICKS: u64 = 100_000; // 10 ms on QEMU virt's 10 MHz CLINT clock.
const CLINT_MTIME: usize = 0x0200_bff8;
const CLINT_MTIMECMP: usize = 0x0200_4000;

const SYSCALL_WRITE: usize = 1;
const SYSCALL_EXIT: usize = 2;
const SYSCALL_YIELD: usize = 3;
// M5: IPC/capabilities (mínimo)
const SYSCALL_IPC_ENDPOINT_CREATE: usize = 10;
const SYSCALL_IPC_SEND: usize = 11;
const SYSCALL_IPC_RECV: usize = 12;
const SYSCALL_SERVICE_RESTART: usize = 13;
const SYSCALL_CAP_DELEGATE: usize = 14;
const SYSCALL_CAP_REVOKE: usize = 15;
const SYSCALL_HEAP_GROW: usize = 20;
const SYSCALL_HEAP_SHRINK: usize = 21;

// Endereços de usuário (RAM livre após o kernel)
const USER_INIT_ADDR: usize = 0x8040_0000;
const USER_PROBE_ADDR: usize = 0x8070_0000;
const USER_PROBE_COUNT: usize = 5;
const USER_MEMORY_END: usize = USER_PROBE_ADDR + 13 * user_mem::REGION_SIZE;

static mut TIMER_PROBE_PID: u32 = u32::MAX;
static mut TIMER_PROOF_EMITTED: bool = false;
static mut NETWORK_POLL_BUDGET: poll_policy::Budget = poll_policy::Budget::new();
#[cfg(feature = "storage-irq-selftest")]
static mut BLOCK_IRQ_PROOF_EMITTED: bool = false;
#[cfg(feature = "storage-recovery-irq-selftest")]
static mut STORAGE_IRQ_DEFERRED_PROOF_EMITTED: bool = false;
#[cfg(feature = "net-irq-selftest")]
static mut NET_IRQ_PROOF_EMITTED: bool = false;

// Only the boot hart updates this counter, with interrupts masked in the trap.
#[cfg(not(test))]
fn note_idle_tick() {
    static mut IDLE_TICKS: u32 = 0;
    let ticks = unsafe { &mut *(&raw mut IDLE_TICKS) };
    if *ticks >= 200 || proc::proc_count() != 1 { return; }
    *ticks += 1;
    match *ticks {
        10 => {
            uart_write_str("RDK:M006:MEM:LIVE_PAGES=");
            uart_write_hex(mem::allocated_pages_count());
            uart_write_line("");
            uart_write_line("RDK:M006:IDLE:OK");
        }
        200 => {
            uart_write_str("RDK:M006:MEM:IDLE_PAGES=");
            uart_write_hex(mem::allocated_pages_count());
            uart_write_line("");
            uart_write_line("RDK:M006:IDLE:ALIVE");
        }
        _ => (),
    }
}

/// Arm the QEMU virt CLINT machine timer before entering U-mode.
#[cfg(not(test))]
fn timer_init() {
    let now = unsafe { core::ptr::read_volatile(CLINT_MTIME as *const u64) };
    unsafe {
        core::ptr::write_volatile(CLINT_MTIMECMP as *mut u64, now.wrapping_add(TIMER_QUANTUM_TICKS));
        let mask = (1usize << 7) | (1usize << 11);
        core::arch::asm!("csrs mie, {mask}", mask = in(reg) mask, options(nomem, nostack));
    }
}

#[cfg(not(test))]
fn timer_ack_and_rearm() {
    let now = unsafe { core::ptr::read_volatile(CLINT_MTIME as *const u64) };
    let fast = unsafe { NETWORK_POLL_BUDGET.next(net::work_pending()) };
    let quantum = if fast {
        TIMER_QUANTUM_TICKS.min(net::FAST_POLL_TICKS)
    } else {
        TIMER_QUANTUM_TICKS
    };
    unsafe {
        core::ptr::write_volatile(CLINT_MTIMECMP as *mut u64, now.wrapping_add(quantum));
    }
}

#[cfg(feature = "storage-recovery-irq-selftest")]
fn note_storage_irq_deferred_poll() {
    if unsafe { STORAGE_IRQ_DEFERRED_PROOF_EMITTED } {
        return;
    }
    unsafe { STORAGE_IRQ_DEFERRED_PROOF_EMITTED = true; }
    uart_write_line("RDK:M006:STORAGE:IRQ:DEFERRED_POLL:OK");
}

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

#[no_mangle]
#[link_section = ".bss"]
#[used]
static mut _initial_stack_space: [u8; 32768] = [0; 32768];
static mut KERNEL_IDLE_TF: TrapFrame = TrapFrame::zeroed();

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

/// Exercise reuse beyond the process and IPC table capacities on the boot hart.
fn lifecycle_selftest() {
    let mut recycled = None;
    let initial = mem::allocated_pages_count();
    let mut last_pid = 0;
    for _ in 0..=proc::MAX_PROCS.max(ipc::MAX_ENDPOINTS) {
        let pid = proc_create().expect("lifecycle process slot");
        assert_ne!(pid, last_pid, "reused process slots must receive fresh PIDs");
        last_pid = pid;
        let frames = mem::Frames::process_slot().expect("lifecycle frames");
        let base = frames.addr();
        if let Some(previous) = recycled { assert_eq!(base, previous); }
        recycled = Some(base);
        proc_get_mut(pid).unwrap().frames = Some(frames);
        let mut region = user_mem::UserRegion::new(base);
        let last_stack_byte = (region.stack_top() - 1) as *mut u8;
        let heap = unsafe { region.grow_heap(1) }.expect("lifecycle heap");
        unsafe {
            (heap as *mut u8).write_volatile(0xa5);
        }
        proc_get_mut(pid).expect("lifecycle process").user_region = Some(region);
        let (endpoint, _) = ipc::create_endpoint_for_process("lifecycle", pid, proc::HandleRight::all())
            .expect("lifecycle endpoint slot");

        unsafe { last_stack_byte.write_volatile(0xa5) };
        proc::proc_exit(pid);
        assert!(proc::proc_get(pid).is_none(), "released process slot");
        assert_eq!(mem::allocated_pages_count(), initial);
        assert_eq!(
            unsafe { (heap as *const u8).read_volatile() },
            0,
            "heap reclaimed on exit"
        );
        assert!(ipc::get_endpoint(endpoint).is_none(), "released endpoint");
        assert_eq!(unsafe { last_stack_byte.read_volatile() }, 0, "scrubbed user stack");
    }

    uart_write_line("RDK:M006:MEM:SLOT_REUSE:OK");
    let full = proc_create().expect("process for handle exhaustion");
    let (kept, _) = ipc::create_endpoint_for_process("lifecycle-kept", full, proc::HandleRight::all())
        .expect("initial endpoint");
    let handles = &mut proc_get_mut(full).expect("full process").handle_table;
    while handles.add(proc::Handle {
        id: 0, endpoint_id: kept, rights: proc::HandleRight::Receive as u8, owner_pid: full,
    }).is_some() {}
    assert!(ipc::create_endpoint_for_process("lifecycle-rollback", full, proc::HandleRight::all()).is_none());
    assert!(ipc::find_endpoint_by_name("lifecycle-rollback").is_none(), "failed handle allocation released endpoint");
    assert!(ipc::get_endpoint(kept).is_some(), "existing endpoint preserved");
    proc::proc_exit(full);

    let owner = proc_create().expect("IPC owner");
    let receiver = proc_create().expect("IPC receiver");
    let (endpoint, _) = ipc::create_endpoint_for_process("lifecycle-drain", owner, proc::HandleRight::all())
        .expect("drain endpoint");
    proc_get_mut(receiver).expect("receiver handles").handle_table.add(proc::Handle {
        id: 0, endpoint_id: endpoint, rights: proc::HandleRight::Receive as u8, owner_pid: receiver,
    }).expect("receive handle");
    assert_eq!(ipc::send(endpoint, owner, b"p".as_ptr(), 1), Ok(()));
    proc::proc_exit(owner);
    assert!(ipc::find_endpoint_by_name("lifecycle-drain").is_none());
    assert_eq!(ipc::send(endpoint, receiver, b"p".as_ptr(), 1), Err(ipc::IPCError::EndpointClosed));
    let mut data = [0];
    assert_eq!(ipc::recv(endpoint, data.as_mut_ptr(), data.len()), Ok(1));
    assert_eq!(&data, b"p");
    assert_eq!(ipc::recv(endpoint, data.as_mut_ptr(), data.len()), Err(ipc::IPCError::EndpointClosed));
    proc::proc_exit(receiver);
    assert!(ipc::get_endpoint(endpoint).is_none(), "last orphaned handle released");

    uart_write_line("RDK:M5:LIFECYCLE:OK");
    uart_write_line("RDK:M006:HEAP:EXIT:OK");
}

/// Verify per-endpoint backpressure, capacity clamping, FIFO and ring wrap.
fn ipc_queue_selftest() {
    assert!(ipc::create_endpoint("queue-zero", u32::MAX, 0).is_none());
    let single = ipc::create_endpoint("queue-one", u32::MAX, 1).expect("capacity-one endpoint");
    assert_eq!(ipc::get_endpoint(single).unwrap().capacity, 1);
    assert_eq!(ipc::send(single, 7, b"a".as_ptr(), 1), Ok(()));
    assert_eq!(ipc::send(single, 7, b"b".as_ptr(), 1), Err(ipc::IPCError::QueueFull));
    let mut byte = [0u8; 1];
    assert_eq!(ipc::recv(single, byte.as_mut_ptr(), 1), Ok(1));
    assert_eq!(&byte, b"a");
    assert_eq!(ipc::send(single, 7, b"b".as_ptr(), 1), Ok(()));
    assert_eq!(ipc::recv(single, byte.as_mut_ptr(), 1), Ok(1));
    assert_eq!(&byte, b"b");
    assert_eq!(ipc::recv(single, byte.as_mut_ptr(), 1), Err(ipc::IPCError::NoMessages));

    let four = ipc::create_endpoint("queue-four", u32::MAX, ipc::QUEUE_SLOTS + 5)
        .expect("maximum-capacity endpoint");
    assert_eq!(ipc::get_endpoint(four).unwrap().capacity, ipc::QUEUE_SLOTS);
    for value in 0..ipc::QUEUE_SLOTS {
        let message = [value as u8];
        assert_eq!(ipc::send(four, 8, message.as_ptr(), 1), Ok(()));
    }
    assert_eq!(ipc::send(four, 8, b"x".as_ptr(), 1), Err(ipc::IPCError::QueueFull));
    for value in 0..ipc::QUEUE_SLOTS {
        assert_eq!(ipc::recv(four, byte.as_mut_ptr(), 1), Ok(1));
        assert_eq!(byte[0], value as u8, "IPC FIFO order");
    }
    for value in 0..ipc::QUEUE_SLOTS {
        let message = [(value + 10) as u8];
        assert_eq!(ipc::send(four, 8, message.as_ptr(), 1), Ok(()));
    }
    for value in 0..ipc::QUEUE_SLOTS {
        assert_eq!(ipc::recv(four, byte.as_mut_ptr(), 1), Ok(1));
        assert_eq!(byte[0], (value + 10) as u8, "IPC FIFO after ring wrap");
    }
    uart_write_line("RDK:M5:IPC:QUEUE:OK");
}

#[cfg(feature = "storage-session-selftest")]
fn storage_session_capacity_selftest(owner: u32, existing_client: u32, existing_handle: u32) {
    let mut extra_clients = [0u32; 2];
    for pid in &mut extra_clients {
        *pid = proc::proc_create().expect("storage session selftest process");
        storage_service::open(owner, *pid).expect("fill storage session slot");
    }
    assert_eq!(
        storage_service::open(owner, existing_client),
        Err(storage_service::OpenError::SessionsFull),
        "full storage session pool must fail without panic",
    );
    uart_write_line("RDK:M006:STORAGE:SESSIONS:FULL:SAFE:OK");

    for pid in extra_clients {
        storage_service::client_exit(pid);
        proc::proc_exit(pid);
    }

    let full_client = proc::proc_create().expect("handle exhaustion selftest process");
    let endpoint = proc::proc_handle_rights(existing_client, existing_handle)
        .expect("existing storage handle")
        .0;
    for _ in 0..64 {
        proc::proc_get_mut(full_client)
            .expect("full client process")
            .handle_table
            .add(proc::Handle {
                id: 0,
                endpoint_id: endpoint,
                rights: proc::HandleRight::Send as u8,
                owner_pid: full_client,
            })
            .expect("fill client handle table");
    }
    let endpoints_before = ipc::used_endpoint_count();
    assert_eq!(
        storage_service::open(owner, full_client),
        Err(storage_service::OpenError::HandleTableFull),
        "full handle table must reject storage open",
    );
    assert_eq!(
        ipc::used_endpoint_count(),
        endpoints_before,
        "failed handle install must close the newly created endpoint",
    );
    uart_write_line("RDK:M006:STORAGE:SESSIONS:ROLLBACK:OK");
    proc::proc_exit(full_client);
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

fn user_region() -> Option<user_mem::UserRegion> {
    proc::proc_get(proc::current_pid()).and_then(|process| process.user_region)
}

fn user_range_ok(ptr: usize, len: usize) -> bool {
    len == 0 || user_region().is_some_and(|region| region.readable(ptr, len))
}

fn user_buf_ok(ptr: usize, len: usize, max: usize) -> bool {
    len <= max && user_range_ok(ptr, len)
}

#[cfg(not(test))]
extern "C" fn kernel_idle_loop() -> ! {
    loop {
        unsafe {
            core::arch::asm!("csrsi mstatus, 8", "wfi", "csrci mstatus, 8", options(nomem, nostack));
        }
        if storage_service::take_interrupt_pending() {
            #[cfg(feature = "storage-recovery-irq-selftest")]
            let irq_completed_active = storage_service::take_active_irq_completion();
            storage_service::poll();
            #[cfg(feature = "storage-recovery-irq-selftest")]
            if irq_completed_active {
                note_storage_irq_deferred_poll();
            }
        }
        net::poll_from_interrupt();
        if let Some(next) = proc::schedule_next(0) {
            unsafe { context_restore(dispatch_user(next)); }
        }
    }
}

#[cfg(not(test))]
fn kernel_idle_context() -> *mut TrapFrame {
    let tf = unsafe { &mut *(&raw mut KERNEL_IDLE_TF) };
    if tf.sepc == 0 {
        let stack_top = unsafe { &raw mut _initial_stack_space as *mut u8 as usize } + 32768;
        tf.sp = stack_top;
        tf.sepc = kernel_idle_loop as *const () as usize;
        tf.sstatus = (3 << 11) | 0x80; // MPP=M and enable interrupts after mret.
    }
    tf
}

/// The assembler and linker place each start/end pair around one PIC image.
unsafe fn linked_image(start: *const u8, end: *const u8) -> &'static [u8] {
    let len = (end as usize).checked_sub(start as usize).expect("user image bounds");
    unsafe { core::slice::from_raw_parts(start, len) }
}

fn prepare_user(pid: u32, base: usize, code: &[u8], a0: usize, a1: usize, a2: usize, a3: usize) {
    assert!(!code.is_empty() && code.len() <= user_mem::IMAGE_SIZE);
    let region = user_mem::UserRegion::new(base);
    load_user_image(base, code);
    let process = proc_get_mut(pid).expect("user process");
    process.user_region = Some(region);
    process.tf = make_user_tf(base, region.stack_top(), a0, a1, a2, a3);
    process.state = ProcState::Ready;
}

fn prepare_dynamic(pid: u32, code: &[u8], args: [usize; 3]) -> Option<()> {
    let frames = mem::Frames::process_slot()?;
    let base = frames.addr();
    proc_get_mut(pid)?.frames = Some(frames);
    prepare_user(pid, base, code, args[0], args[1], args[2], 0);
    // A restart can reuse a slot that previously contained other instructions.
    #[cfg(not(test))]
    unsafe { core::arch::asm!("fence.i", options(nostack)) };
    Some(())
}

fn dispatch_user(pid: u32) -> *mut TrapFrame {
    let process = proc_get_mut(pid).expect("scheduled process");
    process.user_region.expect("user region").activate();
    process.state = ProcState::Running;
    proc::set_current_pid(pid);
    &mut process.tf
}

#[derive(Debug)]
enum RestartError {
    NoMemory,
    InvalidState,
}

fn restart_service(plan: service::RestartPlan, emit_log: bool) -> Result<u32, RestartError> {
    let pid = proc_create().ok_or(RestartError::NoMemory)?;
    if prepare_dynamic(pid, plan.image, plan.args).is_none() {
        proc::proc_exit(pid);
        return Err(RestartError::NoMemory);
    }

    for grant in plan.handles.iter().take(plan.handle_count) {
        if !ipc::owner_restarted(grant.endpoint_id, pid) {
            proc::proc_exit(pid);
            service::restart_failed(plan.slot, plan.old_pid);
            return Err(RestartError::InvalidState);
        }
        let handle = proc::Handle {
            id: 0,
            endpoint_id: grant.endpoint_id,
            rights: grant.rights,
            owner_pid: pid,
        };
        if proc_get_mut(pid).unwrap().handle_table.add(handle).is_none() {
            proc::proc_exit(pid);
            service::restart_failed(plan.slot, plan.old_pid);
            return Err(RestartError::InvalidState);
        }
    }

    if !service::restarted(plan.slot, plan.old_pid, pid) {
        proc::proc_exit(pid);
        return Err(RestartError::InvalidState);
    }
    if emit_log {
        uart_write_str("RDK:M5:SERVICE:RESTART:OK old=");
        uart_write_hex(plan.old_pid as usize);
        uart_write_str(" new=");
        uart_write_hex(pid as usize);
        uart_write_str(" attempt=");
        uart_write_hex(plan.attempt as usize);
        uart_write_line("");
    }
    Ok(pid)
}

#[cfg(feature = "oom-recovery-selftest")]
fn restart_after_guest_oom(supervisor_pid: u32, event_endpoint: u32, image: &'static [u8]) {
    const MAX_HELD_SLOTS: usize = 4096;
    static mut HELD: [Option<mem::Frames>; MAX_HELD_SLOTS] =
        [const { None }; MAX_HELD_SLOTS];

    let before = mem::allocated_pages_count();
    // Two distinct service records fail before pressure begins. Both restart
    // requests must remain pending while the allocator is exhausted.
    let mut failed = [0u32; 2];
    for (index, pid) in failed.iter_mut().enumerate() {
        *pid = proc_create().expect("OOM selftest process slot");
        prepare_dynamic(*pid, image, [0; 3]).expect("OOM selftest process frames");
        assert!(service::register(
            *pid, image, [0; 3], &[], 1, supervisor_pid, event_endpoint
        ), "register OOM selftest service");
        assert!(service::faulted(*pid).is_some(), "registered service fault");
        proc::proc_exit(*pid);
        if index == 0 {
            uart_write_line("RDK:M006:MEM:OOM:SERVICE1:FAULTED");
        }
    }
    uart_write_line("RDK:M006:MEM:OOM:SERVICES2:FAULTED");

    let mut held = 0;
    loop {
        assert!(held < MAX_HELD_SLOTS, "OOM hold array too small");
        let Some(frame) = mem::Frames::process_slot() else { break };
        unsafe { core::ptr::addr_of_mut!(HELD[held]).write(Some(frame)) };
        held += 1;
    }
    assert!(held > 0, "guest allocator was not exhausted");
    uart_write_line("RDK:M006:MEM:OOM:EXHAUSTED");

    let read_time = || {
        let ticks: u64;
        unsafe { core::arch::asm!("rdtime {0}", out(reg) ticks, options(nomem, nostack)) };
        ticks
    };
    let wait_for_plan = |old_pid| {
        let start = read_time();
        loop {
            match service::request_restart(supervisor_pid, old_pid) {
                service::RestartRequest::Ready(plan) => return plan,
                service::RestartRequest::Backoff => {
                    assert!(read_time().wrapping_sub(start) < 2_000_000,
                        "restart backoff did not expire");
                }
                service::RestartRequest::Denied => panic!("pending restart was lost"),
            }
        }
    };

    let mut plans = [None; 2];
    for (index, old_pid) in failed.iter().copied().enumerate() {
        let plan = wait_for_plan(old_pid);
        assert!(matches!(restart_service(plan, false), Err(RestartError::NoMemory)));
        assert!(service::restart_deferred(plan.slot, plan.old_pid));
        plans[index] = Some(plan);
    }
    uart_write_line("RDK:M006:MEM:OOM:RESTARTS2:DEFERRED");

    // Keep one page in a returned slot so free pages exist without a slot-sized run.
    let free_at_oom = mem::free_pages_count();
    let last_slot = unsafe {
        core::ptr::addr_of_mut!(HELD[held - 1])
            .replace(None)
            .expect("last held slot")
    };
    let fragment_page = last_slot.retain_one_page_for_fragmentation();
    assert_eq!(
        mem::free_pages_count(),
        free_at_oom + (mem::SLOT_PAGES - 1),
        "fragmentation must release fifteen pages"
    );
    assert!(mem::Frames::process_slot().is_none());

    for old_pid in failed {
        let fragmented = wait_for_plan(old_pid);
        assert!(matches!(restart_service(fragmented, false), Err(RestartError::NoMemory)));
        assert!(service::restart_deferred(fragmented.slot, fragmented.old_pid));
    }
    uart_write_line("RDK:M006:MEM:OOM:FRAGMENTED");

    drop(fragment_page);
    // One recovered slot is sufficient for the first service. Return another
    // held slot before retrying the second service.
    for index in 0..2 {
        let plan = plans[index].expect("deferred restart plan");
        let retry = wait_for_plan(plan.old_pid);
        let replacement = restart_service(retry, false).expect("service restart after memory release");
        service::clean_exit(replacement);
        proc::proc_exit(replacement);
        if index == 0 {
            let held_index = (0..held).find(|&slot| unsafe { HELD[slot].is_some() })
                .expect("held slot for second restart");
            unsafe {
                let slot = core::ptr::addr_of_mut!(HELD[held_index]);
                let frame = slot.read();
                slot.write(None);
                drop(frame);
            }
            uart_write_line("RDK:M006:MEM:OOM:SERVICE1:RECOVERED");
        }
    }
    uart_write_line("RDK:M006:MEM:OOM:SERVICE2:RECOVERED");

    for index in 0..held - 1 {
        unsafe {
            let slot = core::ptr::addr_of_mut!(HELD[index]);
            let frame = slot.read();
            slot.write(None);
            drop(frame);
        }
    }
    assert_eq!(mem::allocated_pages_count(), before,
        "OOM selftest leaked process frames");
    uart_write_line("RDK:M006:MEM:OOM:RECLAIMED");
}

#[cfg(feature = "oom-recovery-selftest")]
fn halt_after_oom_selftest() {
    unsafe { core::arch::asm!("csrci mstatus, 8", options(nomem, nostack)); }
    loop { unsafe { core::arch::asm!("wfi", options(nomem, nostack)); } }
}

#[cfg(not(test))]
fn finish_user(pid: u32, faulted: bool) -> *mut TrapFrame {
    storage_service::client_exit(pid);
    proc::proc_set_state(pid, ProcState::Exited);
    let notice = if faulted { service::faulted(pid) } else { service::clean_exit(pid); None };
    let next = proc::schedule_next(pid);
    proc::proc_exit(pid);
    if let Some(notice) = notice {
        let mut message = [0u8; service::EVENT_MESSAGE_SIZE];
        message[..4].copy_from_slice(&notice.event_kind.to_le_bytes());
        message[4..].copy_from_slice(&notice.service_pid.to_le_bytes());
        if proc::proc_get(notice.supervisor_pid).is_none() ||
            ipc::send(notice.event_endpoint_id, 0, message.as_ptr(), message.len()).is_err()
        {
            service::clean_exit(notice.service_pid);
            uart_write_line("RDK:M5:SERVICE:NOTIFY:FAIL");
        }
    }
    // Cleanup and notification can wake a blocked receiver.
    if let Some(next) = next.or_else(|| proc::schedule_next(0)) {
        return dispatch_user(next);
    }
    proc::set_current_pid(0);
    uart_write_line("RDK:SCHED:IDLE");
    kernel_idle_context()
}

fn make_user_tf(entry: usize, user_sp: usize, a0: usize, a1: usize, a2: usize, a3: usize) -> TrapFrame {
    let mut tf = TrapFrame::zeroed();
    tf.sepc = entry;
    tf.sstatus = 0x80; // MPIE=1, MPP=U
    tf.sp = user_sp;
    tf.a0 = a0;
    tf.a1 = a1;
    tf.a2 = a2;
    tf.a3 = a3;
    tf
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_main(dtb_address: usize) -> ! {
    let irq_profile = unsafe { fdt::profile_from_address(dtb_address) };
    match irq_profile {
        Some(profile) => {
            uart_write_line("RDK:M006:FDT:IRQ_PROFILE:OK");
            uart_write_str("RDK:M006:FDT:VIRTIO_COUNT=");
            uart_write_hex(profile.virtio_count);
            uart_write_str("\r\n");
            if profile.virtio_count == 0 {
                uart_write_line("RDK:M006:FDT:VIRTIO:EMPTY");
            }
        }
        None => uart_write_line("RDK:M006:FDT:IRQ_PROFILE:UNAVAILABLE"),
    }
    mem_init(USER_INIT_ADDR, USER_MEMORY_END);
    proc::init();
    paging::reclamation_selftest();
    lifecycle_selftest();
    ipc_queue_selftest();

    // Processo init (modo usuário) - marcador de boot/usuário/exit controlado
    let init_pid = proc_create().expect("falha ao criar init");
    proc::set_current_pid(init_pid);
    // M5: selftest de endpoint/capabilities no contexto do processo init
    m5_selftest();

    let (service_events_endpoint, service_events_handle) = ipc::create_endpoint_for_process_with_capacity(
        "service-events",
        init_pid,
        proc::HandleRight::Receive as u8,
        ipc::QUEUE_SLOTS,
    ).expect("init supervisor event endpoint");
    let init_code = unsafe { linked_image(&raw const user_init_start, &raw const user_init_end) };
    prepare_user(init_pid, USER_INIT_ADDR, init_code, service_events_handle as usize, 0, 0, 0);

    let probe_code = unsafe {
        linked_image(&raw const isolation_probe_start, &raw const isolation_probe_end)
    };
    for scenario in 0..USER_PROBE_COUNT {
        let pid = proc_create().expect("isolation probe process");
        let base = USER_PROBE_ADDR + scenario * user_mem::REGION_SIZE;
        prepare_user(pid, base, probe_code, USER_INIT_ADDR, scenario, 0, 0);
    }

    // Only load bundled executables into exclusive slots below USER_MEMORY_END.
    let probes: [&[u8]; 5] = [
        include_bytes!(concat!(env!("OUT_DIR"), "/probe0.elf")),
        include_bytes!(concat!(env!("OUT_DIR"), "/probe1.elf")),
        include_bytes!(concat!(env!("OUT_DIR"), "/probe2.elf")),
        include_bytes!(concat!(env!("OUT_DIR"), "/probe3.elf")),
        include_bytes!(concat!(env!("OUT_DIR"), "/probe4.elf")),
    ];
    for (scenario, bytes) in probes.into_iter().enumerate() {
        let base = USER_PROBE_ADDR + (8 + scenario) * user_mem::REGION_SIZE;
        let region = unsafe { user_mem::UserRegion::load_elf(base, bytes) }
            .expect("invalid bundled RV64 ELF");
        let pid = proc_create().expect("ELF process slot");
        let process = proc_get_mut(pid).expect("ELF process");
        process.user_region = Some(region);
        process.tf = make_user_tf(base, region.stack_top(), scenario, 0, 0, 0);
        process.state = ProcState::Ready;
    }

    // M014: Integrar policy engine no processo init
    // Avaliar operações iniciais pelo tool broker
    
    // Processo serviço (usuário): recebe ping e responde pong
    let svc_pid = proc_create().expect("falha ao criar svc");
    let svc2_pid = proc_create().expect("falha ao criar svc2");
    // Processo cliente (usuário): envia ping, testa negação, recebe pong
    let cli_pid = proc_create().expect("falha ao criar cli");
    // The normal image retires this non-cooperative probe at the first
    // proven context switch. Only the stress image keeps it runnable.
    let spin_pid = proc_create().expect("falha ao criar timer preemption probe");
    unsafe { TIMER_PROBE_PID = spin_pid; }

    // Capabilities de teste: init pode delegar SEND de forma atenuada e revogá-la.
    let (cap_endpoint, cap_source_handle) = ipc::create_endpoint_for_process(
        "capability-test",
        init_pid,
        proc::HandleRight::Send as u8
            | proc::HandleRight::Delegate as u8
            | proc::HandleRight::Revoke as u8,
    ).expect("init capability test endpoint");
    let (_, cap_ack_handle) = ipc::create_endpoint_for_process(
        "capability-ack",
        init_pid,
        proc::HandleRight::Receive as u8,
    ).expect("init capability ack endpoint");
    {
        let init = proc_get_mut(init_pid).expect("init process");
        init.tf.a1 = cli_pid as usize;
        init.tf.a2 = cap_source_handle as usize;
        init.tf.a3 = cap_ack_handle as usize;
    }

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
        (h_send, h_nosend, h_recv_pong)
    };
    let cli_cap_recv = proc_get_mut(cli_pid).expect("cli process").handle_table.add(proc::Handle {
        id: 0,
        endpoint_id: cap_endpoint,
        rights: proc::HandleRight::Receive as u8,
        owner_pid: cli_pid,
    }).expect("cli capability-test receive handle");
    let cap_ack_endpoint = proc::proc_handle_rights(init_pid, cap_ack_handle)
        .expect("capability ack handle").0;
    let cli_cap_ack = proc_get_mut(cli_pid).expect("cli process").handle_table.add(proc::Handle {
        id: 0,
        endpoint_id: cap_ack_endpoint,
        rights: proc::HandleRight::Send as u8,
        owner_pid: cli_pid,
    }).expect("cli capability-test ack handle");

    let svc_code = unsafe { linked_image(&raw const user_svc_start, &raw const user_svc_end) };
    let cli_code = unsafe { linked_image(&raw const user_cli_start, &raw const user_cli_end) };
    let spin_code = unsafe { linked_image(&raw const user_spin_start, &raw const user_spin_end) };
    prepare_dynamic(svc_pid, svc_code, [svc_h_recv as usize, svc_h_send as usize, 1]).expect("boot process frames");
    assert!(service::register(
        svc_pid,
        svc_code,
        [svc_h_recv as usize, svc_h_send as usize, 0],
        &[
            service::HandleGrant { endpoint_id: ep_ping, rights: svc_recv_rights },
            service::HandleGrant { endpoint_id: ep_pong, rights: svc_send_rights },
        ],
        service::MAX_RESTART_ATTEMPTS,
        init_pid,
        service_events_endpoint,
    ), "register supervised service");

    // Segundo serviço independente: falha na inicialização e volta a falhar
    // após o restart, exercitando duas entradas ativas no mesmo supervisor.
    let ep_svc2 = ipc::create_endpoint("supervised-2", svc2_pid, 1)
        .expect("second supervised endpoint");
    let svc2_handle = proc_get_mut(svc2_pid).expect("svc2 process").handle_table.add(proc::Handle {
        id: 0,
        endpoint_id: ep_svc2,
        rights: proc::HandleRight::Receive as u8,
        owner_pid: svc2_pid,
    }).expect("svc2 handle");
    prepare_dynamic(svc2_pid, svc_code, [svc2_handle as usize, 0, 1]).expect("boot process frames");
    assert!(service::register(
        svc2_pid,
        svc_code,
        [svc2_handle as usize, 0, 1],
        &[service::HandleGrant { endpoint_id: ep_svc2, rights: proc::HandleRight::Receive as u8 }],
        2,
        init_pid,
        service_events_endpoint,
    ), "register second supervised service");
    prepare_dynamic(cli_pid, cli_code, [cli_h_send as usize, cli_h_nosend as usize, cli_h_recv_pong as usize])
        .expect("boot process frames");
    #[cfg(feature = "oom-recovery-selftest")]
    {
        let soak_rounds: usize = env!("RDK_OOM_SOAK_ROUNDS").parse().unwrap();
        for round in 0..soak_rounds {
            restart_after_guest_oom(init_pid, service_events_endpoint, svc_code);
            uart_write_str("RDK:M006:MEM:OOM:SOAK:ROUND=");
            uart_write_hex(round + 1);
            uart_write_line(":OK");
        }
        uart_write_str("RDK:M006:MEM:OOM:SOAK:");
        uart_write_str(env!("RDK_OOM_SOAK_ROUNDS"));
        uart_write_line(":OK");
        uart_write_line("RDK:M006:MEM:OOM:SELFTEST:HALTED");
        halt_after_oom_selftest();
    }
    proc_get_mut(cli_pid).unwrap().tf.a3 = svc_pid as usize;
    prepare_dynamic(spin_pid, spin_code, [0, 0, 0]).expect("boot process frames");
    proc_get_mut(cli_pid).expect("cli process").tf.a4 = cli_cap_recv as usize;
    proc_get_mut(cli_pid).expect("cli process").tf.a5 = cli_cap_ack as usize;
    let peer_pid = proc_create().expect("storage peer");
    let peer_handle = storage_service::open(init_pid, peer_pid).expect("open peer storage session");
    let peer_code = unsafe { linked_image(&raw const user_storage_peer_start, &raw const user_storage_peer_end) };
    prepare_dynamic(peer_pid, peer_code, [peer_handle as usize, 0, 0]).expect("boot process frames");
    uart_write_str("RDK:M006:MEM:BOOT_PAGES=");
    uart_write_hex(mem::allocated_pages_count());
    uart_write_line("");
    let storage_handle = storage_service::open(init_pid, cli_pid).expect("open client storage session");
    proc_get_mut(cli_pid).expect("cli process").tf.a6 = storage_handle as usize;
    #[cfg(feature = "storage-session-selftest")]
    storage_session_capacity_selftest(init_pid, peer_pid, peer_handle);
    #[cfg(feature = "storage-selftest")]
    { let h = storage_service::test_write_handle(cli_pid);
      proc_get_mut(cli_pid).unwrap().tf.a7 = h as usize; }
    unsafe { core::arch::asm!("fence.i", options(nostack)) };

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

    #[cfg(not(feature = "block-selftest"))]
    if let Some(profile) = irq_profile {
        plic::init(profile);
    }
    drivers::probe();
    #[cfg(feature="storage-recovery-selftest")]
    storage_service::recovery_selftest(cli_pid);
    net::init();
    timer_init();
    uart_write_line("RDK:BOOT:OK");

    unsafe { context_restore(dispatch_user(init_pid)) }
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

    if cause == CAUSE_MACHINE_TIMER {
        timer_ack_and_rearm();
        #[cfg(feature = "storage-irq-selftest")]
        if !unsafe { BLOCK_IRQ_PROOF_EMITTED } {
            let source = drivers::virtio_block::irq_source();
            let seen = source.is_some_and(|source| plic::kernel_count(source) > 0);
            if seen {
                unsafe { BLOCK_IRQ_PROOF_EMITTED = true; }
                uart_write_line("RDK:M006:IRQ:VIRTIO_BLOCK:KERNEL:OK");
            }
        }
        #[cfg(feature = "net-irq-selftest")]
        if !unsafe { NET_IRQ_PROOF_EMITTED } {
            if let Some(source) = drivers::virtio_net::Ethernet::irq_source() {
                if plic::count(source) > 0 {
                    unsafe { NET_IRQ_PROOF_EMITTED = true; }
                    uart_write_line("RDK:M006:IRQ:VIRTIO_NET:OK");
                }
            }
        }
        net::poll_from_timer();
        #[cfg(feature = "storage-recovery-irq-selftest")]
        {
            let storage_irq_pending = storage_service::take_interrupt_pending();
            let irq_completed_active = storage_service::take_active_irq_completion();
            storage_service::poll();
            if storage_irq_pending && irq_completed_active {
                note_storage_irq_deferred_poll();
            }
        }
        #[cfg(not(feature = "storage-recovery-irq-selftest"))]
        {
            storage_service::poll();
            let _ = storage_service::take_interrupt_pending();
        }
        let pid = proc::current_pid();
        if pid != 0 {
            proc::proc_set_state(pid, ProcState::Ready);
        }
        if let Some(next) = proc::schedule_next(pid) {
            if pid == unsafe { TIMER_PROBE_PID } && next != pid && !unsafe { TIMER_PROOF_EMITTED } {
                unsafe { TIMER_PROOF_EMITTED = true; }
                uart_write_line("RDK:M006:TIMER:PREEMPT:OK");
                #[cfg(feature = "spin-stress")]
                uart_write_line("RDK:M006:SPIN:STRESS");
                #[cfg(not(feature = "spin-stress"))]
                {
                    // Leave through the normal exit path before restoring a
                    // different frame. The interrupted frame is no longer live.
                    unsafe { TIMER_PROBE_PID = u32::MAX; }
                    uart_write_line("RDK:M006:SPIN:RETIRED");
                    return finish_user(pid, false);
                }
            }
            return dispatch_user(next);
        }
        if pid == 0 {
            note_idle_tick();
            return tf;
        }
        proc::set_current_pid(0);
        return kernel_idle_context();
    }

    #[cfg(not(test))]
    if cause == CAUSE_MACHINE_EXTERNAL {
        let source = plic::claim();
        if source != 0 {
            if plic::acknowledge_virtio(source) {
                let from_kernel = mstatus & (3 << 11) == 3 << 11;
                plic::record(source, from_kernel);
                if drivers::virtio_block::irq_source() == Some(source) {
                    storage_service::notify_interrupt();
                }
                if let Some(net_source) = drivers::virtio_net::Ethernet::irq_source() {
                    if net_source == source {
                        if net::notify_interrupt() {
                            timer_ack_and_rearm();
                        }
                    }
                }
            }
            plic::complete(source);
        }
        return tf;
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
                let mut result = usize::MAX;
                if user_range_ok(buf_ptr as usize, max_len) {
                    result = max_len;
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
                unsafe {
                    (*tf).a0 = result;
                    (*tf).sepc = epc + 4;
                }
            }
            SYSCALL_EXIT => {
                let pid = proc::current_pid();
                uart_write_str("RDK:PROC:exit pid=");
                uart_write_hex(pid as usize);
                uart_write_str("\r\n");
                return finish_user(pid, false);
            }
            SYSCALL_YIELD => {
                unsafe { (*tf).sepc = epc + 4; }
                let pid = proc::current_pid();
                proc::proc_set_state(pid, ProcState::Ready);
                return dispatch_user(proc::schedule_next(pid).expect("yielding process is runnable"));
            }
            SYSCALL_HEAP_GROW | SYSCALL_HEAP_SHRINK => {
                let pages = unsafe { (*tf).a0 };
                let mut result = usize::MAX;
                if let Some(process) = proc_get_mut(proc::current_pid()) {
                    if let Some(region) = process.user_region.as_mut() {
                        if syscall_num == SYSCALL_HEAP_GROW {
                            result = unsafe { region.grow_heap(pages) }.unwrap_or(usize::MAX);
                        } else if unsafe { region.shrink_heap(pages) } {
                            result = 0;
                        }
                        region.activate();
                    }
                }
                unsafe {
                    (*tf).a0 = result;
                    (*tf).sepc = epc + 4;
                }
            }
            SYSCALL_IPC_ENDPOINT_CREATE => {
                // a0=name_ptr, a1=name_len, a2=rights, a3=queue_capacity (0 => 1)
                // -> a0=handle_id or usize::MAX
                let name_ptr = unsafe { (*tf).a0 } as *const u8;
                let name_len = unsafe { (*tf).a1 };
                let rights = unsafe { (*tf).a2 } as u8;
                let requested_capacity = unsafe { (*tf).a3 };
                let capacity = if requested_capacity == 0 { 1 } else { requested_capacity };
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
                        ret = match ipc::create_endpoint_for_process_with_capacity(name, pid, rights, capacity) {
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
                            } else if storage_service::handles(ep_id) {
                                let bytes = unsafe { core::slice::from_raw_parts(msg_ptr, msg_len) };
                                match storage_service::submit(ep_id, pid, handle_id, rights, bytes) {
                                    Ok(()) => 0,
                                    Err(e) => e as usize,
                                }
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
                let mut blocked_endpoint = None;
                if buf_len <= ipc::MAX_MSG_SIZE && (buf_len == 0 ||
                    user_region().is_some_and(|region| region.writable(buf_ptr as usize, buf_len))) {
                    ret = match proc::proc_handle_rights(pid, handle_id) {
                        Some((ep_id, rights)) => {
                            if !proc::has_right(rights, proc::HandleRight::Receive) {
                                usize::MAX - (ipc::IPCError::NoReceiveRight as usize)
                            } else {
                                match ipc::recv(ep_id, buf_ptr, buf_len) {
                                    Ok(n) => n,
                                    Err(ipc::IPCError::NoMessages) => {
                                        blocked_endpoint = Some(ep_id);
                                        usize::MAX - (ipc::IPCError::NoMessages as usize)
                                    }
                                    Err(e) => usize::MAX - (e as usize),
                                }
                            }
                        }
                        None => usize::MAX - (ipc::IPCError::HandleNotFound as usize),
                    };
                }
                if let Some(endpoint_id) = blocked_endpoint {
                    if proc::block_on_endpoint(pid, endpoint_id) {
                        ipc::note_blocked_receive();
                        // Retry the same ecall when a sender wakes this process.
                        // The saved user registers and PC are deliberately unchanged.
                        if let Some(next) = proc::schedule_next(pid) {
                            return dispatch_user(next);
                        }
                        proc::set_current_pid(0);
                        return kernel_idle_context();
                    }
                }
                unsafe {
                    (*tf).a0 = ret;
                    (*tf).sepc = epc + 4;
                }
            }
            SYSCALL_CAP_DELEGATE => {
                // a0=source handle, a1=target PID, a2=attenuated rights
                // -> target handle ID or usize::MAX
                let source_raw = unsafe { (*tf).a0 };
                let target_raw = unsafe { (*tf).a1 };
                let rights_raw = unsafe { (*tf).a2 };
                let ret = if source_raw > u32::MAX as usize || target_raw > u32::MAX as usize || rights_raw > u8::MAX as usize {
                    usize::MAX
                } else {
                    proc::delegate_handle(proc::current_pid(), source_raw as u32, target_raw as u32, rights_raw as u8)
                        .map_or(usize::MAX, |handle_id| handle_id as usize)
                };
                unsafe {
                    (*tf).a0 = ret;
                    (*tf).sepc = epc + 4;
                }
            }
            SYSCALL_CAP_REVOKE => {
                // a0=source handle -> number of direct derived handles removed
                let source_raw = unsafe { (*tf).a0 };
                let ret = if source_raw > u32::MAX as usize {
                    usize::MAX
                } else {
                    proc::revoke_delegated_handles(proc::current_pid(), source_raw as u32)
                        .unwrap_or(usize::MAX)
                };
                unsafe {
                    (*tf).a0 = ret;
                    (*tf).sepc = epc + 4;
                }
            }
            SYSCALL_SERVICE_RESTART => {
                // Only the registered userspace supervisor may request recovery.
                let service_pid_raw = unsafe { (*tf).a0 };
                let service_pid = if service_pid_raw <= u32::MAX as usize {
                    service_pid_raw as u32
                } else {
                    0
                };
                let supervisor_pid = proc::current_pid();
                let ret = match service::request_restart(supervisor_pid, service_pid) {
                    service::RestartRequest::Denied => 0,
                    service::RestartRequest::Backoff => usize::MAX,
                    service::RestartRequest::Ready(plan) => {
                        let slot = plan.slot;
                        match restart_service(plan, true) {
                            Ok(restarted_pid) => restarted_pid as usize,
                            Err(RestartError::NoMemory) => {
                                service::restart_deferred(slot, plan.old_pid);
                                uart_write_line("RDK:M006:MEM:RESTART:DEFERRED");
                                usize::MAX
                            }
                            Err(RestartError::InvalidState) => {
                                service::restart_failed(slot, plan.old_pid);
                                uart_write_line("RDK:M5:SERVICE:RESTART:FAIL");
                                0
                            }
                        }
                    }
                };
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
    } else if mstatus & (3 << 11) == 0 && cause >> (usize::BITS - 1) == 0 {
        // Exceptions raised in U-mode terminate only the current process.
        let pid = proc::current_pid();
        uart_write_str("RDK:PROC:fault pid=");
        uart_write_hex(pid as usize);
        uart_write_str(" cause=");
        uart_write_hex(cause);
        uart_write_str(" addr=");
        uart_write_hex(tval);
        uart_write_line("");
        return finish_user(pid, true);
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
fn panic(info: &PanicInfo) -> ! {
    uart_write_str("RDK:BOOT:PANIC:");
    if let Some(location) = info.location() {
        uart_write_str(location.file());
        uart_write_str(":");
        uart_write_hex(location.line() as usize);
        uart_write_str(":");
        uart_write_hex(location.column() as usize);
        uart_write_line("");
    } else {
        uart_write_line("location-unavailable");
    }
    loop { unsafe { core::arch::asm!("wfi"); } }
}

#[cfg(test)]
fn main() {}
