//! Built-in network applications. This layer uses socket APIs only.

use smoltcp::{
    iface::{SocketHandle, SocketSet},
    socket::{tcp, udp},
    time::Duration,
};

pub const ECHO_PORT: u16 = 47030;
const DATAGRAM_SIZE: usize = 1472;
const UDP_QUEUE_PACKETS: usize = 128;
const UDP_PACKETS_PER_POLL: usize = 128;
const UDP_PENDING_PACKETS: usize = 1024;
const TCP_BUFFER_SIZE: usize = 2048;
const TCP_SESSIONS: usize = 4;
pub const SOCKET_COUNT: usize = TCP_SESSIONS + 2;
static mut UDP_PENDING: [PendingDatagram; UDP_PENDING_PACKETS] =
    [const { PendingDatagram::EMPTY }; UDP_PENDING_PACKETS];

struct TcpBuffers {
    rx: [u8; TCP_BUFFER_SIZE],
    tx: [u8; TCP_BUFFER_SIZE],
}

pub struct Buffers {
    udp_rx_meta: [udp::PacketMetadata; UDP_QUEUE_PACKETS],
    udp_tx_meta: [udp::PacketMetadata; UDP_QUEUE_PACKETS],
    udp_rx: [u8; DATAGRAM_SIZE * UDP_QUEUE_PACKETS],
    udp_tx: [u8; DATAGRAM_SIZE * UDP_QUEUE_PACKETS],
    tcp: [TcpBuffers; TCP_SESSIONS],
}

impl Buffers {
    pub const fn new() -> Self {
        Self {
            udp_rx_meta: [udp::PacketMetadata::EMPTY; UDP_QUEUE_PACKETS],
            udp_tx_meta: [udp::PacketMetadata::EMPTY; UDP_QUEUE_PACKETS],
            udp_rx: [0; DATAGRAM_SIZE * UDP_QUEUE_PACKETS],
            udp_tx: [0; DATAGRAM_SIZE * UDP_QUEUE_PACKETS],
            tcp: [const {
                TcpBuffers {
                    rx: [0; TCP_BUFFER_SIZE],
                    tx: [0; TCP_BUFFER_SIZE],
                }
            }; TCP_SESSIONS],
        }
    }
}

#[derive(Clone, Copy)]
struct PendingDatagram {
    endpoint: smoltcp::wire::IpEndpoint,
    len: u16,
    payload: [u8; DATAGRAM_SIZE],
}

impl PendingDatagram {
    const EMPTY: Self = Self {
        endpoint: smoltcp::wire::IpEndpoint::new(
            smoltcp::wire::IpAddress::Ipv4(smoltcp::wire::Ipv4Address::UNSPECIFIED),
            0,
        ),
        len: 0,
        payload: [0; DATAGRAM_SIZE],
    };
}

pub struct Echo {
    udp: SocketHandle,
    tcp: [SocketHandle; TCP_SESSIONS],
    pending_head: usize,
    pending_len: usize,
}

impl Echo {
    pub fn register<'a>(sockets: &mut SocketSet<'a>, buffers: &'a mut Buffers) -> Self {
        let mut udp = udp::Socket::new(
            udp::PacketBuffer::new(&mut buffers.udp_rx_meta[..], &mut buffers.udp_rx[..]),
            udp::PacketBuffer::new(&mut buffers.udp_tx_meta[..], &mut buffers.udp_tx[..]),
        );
        udp.bind(ECHO_PORT).expect("new UDP socket");
        let udp = sockets.add(udp);
        let tcp = buffers.tcp.each_mut().map(|buffers| {
            let mut socket = tcp::Socket::new(
                tcp::SocketBuffer::new(&mut buffers.rx[..]),
                tcp::SocketBuffer::new(&mut buffers.tx[..]),
            );
            socket.set_timeout(Some(Duration::from_secs(30)));
            socket.listen(ECHO_PORT).expect("new TCP socket");
            sockets.add(socket)
        });
        Self {
            udp,
            tcp,
            pending_head: 0,
            pending_len: 0,
        }
    }

    pub fn poll(&mut self, sockets: &mut SocketSet<'_>) {
        // SAFETY: one hart owns the network runtime and polls it non-reentrantly.
        let pending = unsafe { &mut *(&raw mut UDP_PENDING) };
        let udp = sockets.get_mut::<udp::Socket>(self.udp);
        crate::net::note_udp_rx_depth(udp.recv_queue());
        // Bound work per timer tick. The RX and TX queues have the same fixed
        // packet limit so bursts cannot grow memory without a configured cap.
        for _ in 0..UDP_PACKETS_PER_POLL {
            if self.pending_len == UDP_PENDING_PACKETS || !udp.can_recv() {
                if self.pending_len == UDP_PENDING_PACKETS {
                    crate::net::note_udp_tx_blocked();
                }
                break;
            }
            let Ok((packet, from)) = udp.recv() else {
                break;
            };
            crate::net::note_udp_rx();
            if packet.len() > DATAGRAM_SIZE {
                continue;
            }
            let len = packet.len();
            let slot = (self.pending_head + self.pending_len) % UDP_PENDING_PACKETS;
            pending[slot].payload[..len].copy_from_slice(packet);
            pending[slot].endpoint = from.endpoint;
            pending[slot].len = len as u16;
            self.pending_len += 1;
        }

        while self.pending_len > 0 && udp.can_send() {
            let datagram = &pending[self.pending_head];
            let len = datagram.len as usize;
            let endpoint = datagram.endpoint;
            let sent = udp.send_slice(&datagram.payload[..len], endpoint).is_ok();
            crate::net::note_udp_tx(sent);
            if !sent {
                break;
            }
            pending[self.pending_head].len = 0;
            self.pending_head = (self.pending_head + 1) % UDP_PENDING_PACKETS;
            self.pending_len -= 1;
        }

        for handle in self.tcp {
            let tcp = sockets.get_mut::<tcp::Socket>(handle);
            if tcp.state() == tcp::State::Closed {
                let _ = tcp.listen(ECHO_PORT);
            }
            if tcp.can_recv() && tcp.can_send() {
                let mut reply = [0; TCP_BUFFER_SIZE];
                let capacity = tcp.send_capacity() - tcp.send_queue();
                let len = tcp.recv_slice(&mut reply[..capacity]).unwrap_or(0);
                let _ = tcp.send_slice(&reply[..len]);
            }
            if tcp.state() == tcp::State::CloseWait && tcp.recv_queue() == 0 {
                tcp.close();
            }
        }
    }

    pub fn has_pending(&self, sockets: &SocketSet<'_>) -> bool {
        self.pending_len > 0 || sockets.get::<udp::Socket>(self.udp).send_queue() > 0
    }
}
