//! Single-interface network runtime for the QEMU RV64 guest.

mod apps;
use crate::drivers::virtio_net as virtio;

use core::arch::asm;
use smoltcp::{
    iface::{Config, Interface, PollIngressSingleResult, SocketHandle, SocketSet, SocketStorage},
    socket::dhcpv4,
    time::Instant,
    wire::{EthernetAddress, IpCidr, Ipv6Address},
};

use crate::uart::uart_write_line;

// Drain bursts from the VirtIO RX ring in one scheduler tick while keeping
// per-tick network work finite and predictable.
const RX_BUDGET: usize = 128;
const TICKS_PER_MILLISECOND: u64 = 10_000;

// Boot and traps use the same hart, with interrupts disabled in kernel code.
// The runtime is initialized once before the first transition to U-mode.
static mut APP_BUFFERS: apps::Buffers = apps::Buffers::new();
static mut SOCKET_STORAGE: [SocketStorage<'static>; apps::SOCKET_COUNT] =
    [SocketStorage::EMPTY; apps::SOCKET_COUNT];
static mut RUNTIME: Option<Runtime> = None;
static mut INTERRUPT_PENDING: bool = false;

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
    if poll_once() {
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
pub fn notify_interrupt() {
    unsafe { INTERRUPT_PENDING = true; }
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
        let _ = poll_once();
    }
}

impl Runtime {
    fn poll(&mut self) {
        let now = clock();
        // Bound receive work so a busy RX queue cannot starve the apps or TX.
        for _ in 0..RX_BUDGET {
            if self
                .interface
                .poll_ingress_single(now, &mut self.device, &mut self.sockets)
                == PollIngressSingleResult::None
            {
                break;
            }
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
        self.interface
            .poll_egress(now, &mut self.device, &mut self.sockets);
    }
}
