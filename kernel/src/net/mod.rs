//! Single-interface network runtime for the QEMU RV64 guest.

mod apps;
use crate::drivers::virtio_net as virtio;

use core::arch::asm;
#[cfg(feature = "net-diagnostics")]
use core::sync::atomic::{AtomicU32, Ordering};
use smoltcp::{
    iface::{Config, Interface, PollIngressSingleResult, SocketHandle, SocketSet, SocketStorage},
    socket::dhcpv4,
    time::Instant,
    wire::{EthernetAddress, IpCidr, Ipv6Address},
};

use crate::uart::uart_write_line;

#[cfg(feature = "net-diagnostics")]
static DIAG: [AtomicU32; 14] = [const { AtomicU32::new(0) }; 14];
#[inline]
pub(crate) fn note_driver_rx() {
    #[cfg(feature = "net-diagnostics")]
    DIAG[0].fetch_add(1, Ordering::Relaxed);
}

#[inline]
pub(crate) fn note_driver_rx_invalid() {
    #[cfg(feature = "net-diagnostics")]
    DIAG[1].fetch_add(1, Ordering::Relaxed);
}

#[inline]
pub(crate) fn note_driver_tx_submit() {
    #[cfg(feature = "net-diagnostics")]
    DIAG[2].fetch_add(1, Ordering::Relaxed);
}

#[inline]
pub(crate) fn note_driver_tx_complete() {
    #[cfg(feature = "net-diagnostics")]
    DIAG[3].fetch_add(1, Ordering::Relaxed);
}

#[inline]
pub(crate) fn note_driver_tx_no_slot() {
    #[cfg(feature = "net-diagnostics")]
    DIAG[4].fetch_add(1, Ordering::Relaxed);
}

#[inline]
pub(crate) fn note_udp_rx() {
    #[cfg(feature = "net-diagnostics")]
    DIAG[5].fetch_add(1, Ordering::Relaxed);
}

#[inline]
pub(crate) fn note_udp_tx(ok: bool) {
    #[cfg(feature = "net-diagnostics")]
    DIAG[if ok { 6 } else { 7 }].fetch_add(1, Ordering::Relaxed);
    #[cfg(not(feature = "net-diagnostics"))]
    let _ = ok;
}

#[inline]
pub(crate) fn note_udp_tx_blocked() {
    #[cfg(feature = "net-diagnostics")]
    DIAG[11].fetch_add(1, Ordering::Relaxed);
}

#[inline]
pub(crate) fn note_udp_rx_depth(bytes: usize) {
    #[cfg(feature = "net-diagnostics")]
    DIAG[12].fetch_max(bytes.min(u32::MAX as usize) as u32, Ordering::Relaxed);
    #[cfg(not(feature = "net-diagnostics"))]
    let _ = bytes;
}

#[inline]
fn note_rx_budget() {
    #[cfg(feature = "net-diagnostics")]
    DIAG[8].fetch_add(1, Ordering::Relaxed);
}

#[cfg(feature = "net-diagnostics")]
fn emit_diagnostics() {
    static TICKS: AtomicU32 = AtomicU32::new(0);
    let tick = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
    if tick % 100 != 0 {
        return;
    }
    let labels = ["rx", "bad", "txsub", "txdone", "txfull", "udprx", "udptx", "udpfail", "rxbudget", "polls", "ingress", "udptxblocked", "udprxhighbytes", "egresspoll"];
    uart_write_line("RDK:NET:DIAG");
    for (index, label) in labels.iter().enumerate() {
        crate::uart::uart_write_str(label);
        crate::uart::uart_write_str("=");
        crate::uart::uart_write_hex(DIAG[index].load(Ordering::Relaxed) as usize);
        crate::uart::uart_write_str(" ");
    }
    uart_write_line("");
}

// Drain bursts from the VirtIO RX ring in one scheduler tick while keeping
// per-tick network work finite and predictable.
const RX_BUDGET: usize = 128;
const TICKS_PER_MILLISECOND: u64 = 10_000;
pub const FAST_POLL_TICKS: u64 = TICKS_PER_MILLISECOND / 2;

// Boot and traps use the same hart, with interrupts disabled in kernel code.
// The runtime is initialized once before the first transition to U-mode.
static mut APP_BUFFERS: apps::Buffers = apps::Buffers::new();
static mut SOCKET_STORAGE: [SocketStorage<'static>; apps::SOCKET_COUNT] =
    [SocketStorage::EMPTY; apps::SOCKET_COUNT];
static mut RUNTIME: Option<Runtime> = None;
static mut INTERRUPT_PENDING: bool = false;
static mut WORK_PENDING: bool = false;
static mut IRQ_PENDING_AT: u64 = 0;
#[cfg(feature = "net-irq-selftest")]
static mut IRQ_POLL_PROOF_EMITTED: bool = false;

pub fn work_pending() -> bool {
    unsafe { INTERRUPT_PENDING || WORK_PENDING }
}

struct Runtime {
    device: virtio::Ethernet,
    interface: Interface,
    sockets: SocketSet<'static>,
    link_local: IpCidr,
    dhcp: SocketHandle,
    echo: apps::Echo,
    serviced_user_ecall: bool,
    serviced_timer_tick: bool,
}

fn ticks() -> u64 {
    let value;
    unsafe { asm!("rdtime {}", out(reg) value, options(nomem, nostack)) };
    value
}

fn clock() -> Instant {
    // QEMU virt publishes a 10 MHz timebase.
    Instant::from_millis((ticks() / TICKS_PER_MILLISECOND) as i64)
}

pub fn init() {
    let Some(mut device) = virtio::Ethernet::probe() else {
        return;
    };

    let mac = device.mac;
    let mut config = Config::new(EthernetAddress(mac).into());
    config.random_seed =
        ticks() ^ u64::from_be_bytes([0, 0, mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]]);
    let mut interface = Interface::new(config, &mut device, clock());
    let link_local = IpCidr::new(
        Ipv6Address::new(
            0xfe80,
            0,
            0,
            0,
            u16::from_be_bytes([mac[0] ^ 2, mac[1]]),
            u16::from_be_bytes([mac[2], 0xff]),
            u16::from_be_bytes([0xfe, mac[3]]),
            u16::from_be_bytes([mac[4], mac[5]]),
        )
        .into(),
        64,
    );
    interface.update_ip_addrs(|addresses| {
        let _ = addresses.push(link_local);
    });

    // SAFETY: rust_main calls init once. The borrowed buffers remain in place
    // and are only accessed through the sockets after registration.
    let mut sockets = SocketSet::new(unsafe { (&mut *(&raw mut SOCKET_STORAGE)).as_mut_slice() });
    let dhcp = sockets.add(dhcpv4::Socket::new());
    let buffers = unsafe { &mut *(&raw mut APP_BUFFERS) };
    let echo = apps::Echo::register(&mut sockets, buffers);
    let runtime = Runtime {
        device,
        interface,
        sockets,
        link_local,
        dhcp,
        echo,
        serviced_user_ecall: false,
        serviced_timer_tick: false,
    };
    unsafe { (&raw mut RUNTIME).write(Some(runtime)) };
    uart_write_line("RDK:NET:VIRTIO:OK");
}

pub fn poll_from_user() {
    // SAFETY: only the single active hart calls this from a non-reentrant trap.
    if poll_once() {
        let first = unsafe {
            let runtime = (&mut *(&raw mut RUNTIME)).as_mut().unwrap();
            let first = !runtime.serviced_user_ecall;
            runtime.serviced_user_ecall = true;
            first
        };
        if first {
            uart_write_line("RDK:NET:USER_POLL:OK");
        }
    }
}

/// Poll the device from the periodic timer so network progress does not
/// depend on a userspace process issuing syscalls or yielding.
pub fn poll_from_timer() {
    // SAFETY: the single hart enters the trap handler with MIE cleared.
    let irq_elapsed = take_interrupt_pending()
        .then(|| ticks().wrapping_sub(unsafe { IRQ_PENDING_AT }));
    if poll_once() {
        if let Some(elapsed) = irq_elapsed {
            note_irq_poll(elapsed);
        }
        #[cfg(feature = "net-diagnostics")]
        emit_diagnostics();
        let first = unsafe {
            let runtime = (&mut *(&raw mut RUNTIME)).as_mut().unwrap();
            let first = !runtime.serviced_timer_tick;
            runtime.serviced_timer_tick = true;
            first
        };
        if first {
            uart_write_line("RDK:M006:NET:TIMER_POLL:OK");
        }
    }
}

fn poll_once() -> bool {
    if let Some(runtime) = unsafe { &mut *(&raw mut RUNTIME) } {
        runtime.poll();
        true
    } else {
        false
    }
}

/// Mark network work for deferred processing after the external trap returns.
pub fn notify_interrupt() -> bool {
    unsafe {
        if INTERRUPT_PENDING {
            return false;
        }
        INTERRUPT_PENDING = true;
        IRQ_PENDING_AT = ticks();
    }
    true
}

pub fn take_interrupt_pending() -> bool {
    unsafe {
        let pending = INTERRUPT_PENDING;
        INTERRUPT_PENDING = false;
        pending
    }
}

pub fn poll_from_interrupt() {
    if take_interrupt_pending() {
        let elapsed = ticks().wrapping_sub(unsafe { IRQ_PENDING_AT });
        let polled = poll_once();
        if polled {
            note_irq_poll(elapsed);
        }
    }
}

fn note_irq_poll(elapsed: u64) {
    #[cfg(feature = "net-irq-selftest")]
    if !unsafe { IRQ_POLL_PROOF_EMITTED } {
        unsafe { IRQ_POLL_PROOF_EMITTED = true; }
        crate::uart::uart_write_str("RDK:M006:NET:IRQ:WAKE_TICKS=");
        crate::uart::uart_write_hex(elapsed as usize);
        uart_write_line("");
        uart_write_line("RDK:M006:NET:IRQ:DEFERRED_POLL:OK");
        if elapsed > 10 * TICKS_PER_MILLISECOND {
            uart_write_line("RDK:M006:NET:IRQ:LATENCY:OVER_10MS");
        }
    }
    #[cfg(not(feature = "net-irq-selftest"))]
    let _ = elapsed;
}

impl Runtime {
    fn poll(&mut self) {
        #[cfg(feature = "net-diagnostics")]
        DIAG[9].fetch_add(1, Ordering::Relaxed);
        let now = clock();
        // Bound receive work so a busy RX queue cannot starve the apps or TX.
        let mut processed = 0;
        for _ in 0..RX_BUDGET {
            let result = self
                .interface
                .poll_ingress_single(now, &mut self.device, &mut self.sockets);
            if result == PollIngressSingleResult::None {
                break;
            }
            processed += 1;
            #[cfg(feature = "net-diagnostics")]
            DIAG[10].fetch_add(1, Ordering::Relaxed);
        }
        let receive_budget_exhausted = processed == RX_BUDGET;
        if receive_budget_exhausted {
            note_rx_budget();
        }
        match self.sockets.get_mut::<dhcpv4::Socket>(self.dhcp).poll() {
            Some(dhcpv4::Event::Configured(lease)) => {
                self.interface.update_ip_addrs(|addresses| {
                    addresses.clear();
                    let _ = addresses.push(self.link_local);
                    let _ = addresses.push(IpCidr::Ipv4(lease.address));
                });
                self.interface.routes_mut().remove_default_ipv4_route();
                if let Some(gateway) = lease.router {
                    let _ = self.interface.routes_mut().add_default_ipv4_route(gateway);
                }
                uart_write_line("RDK:NET:DHCP:BOUND");
            }
            Some(dhcpv4::Event::Deconfigured) => {
                self.interface.update_ip_addrs(|addresses| {
                    addresses.clear();
                    let _ = addresses.push(self.link_local);
                });
                self.interface.routes_mut().remove_default_ipv4_route();
                uart_write_line("RDK:NET:DHCP:DECONFIGURED");
            }
            None => {}
        }
        self.echo.poll(&mut self.sockets);
        unsafe {
            WORK_PENDING = receive_budget_exhausted || self.echo.has_pending(&self.sockets);
        }
        self.interface
            .poll_egress(now, &mut self.device, &mut self.sockets);
        #[cfg(feature = "net-diagnostics")]
        DIAG[13].fetch_add(1, Ordering::Relaxed);
    }
}
