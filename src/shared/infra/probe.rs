//! Is an address there: a TCP connect to a port, or an ICMP echo without privileges and how long it took.

use std::io::ErrorKind;
use std::mem::MaybeUninit;
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use socket2::{Domain, Protocol, Socket, Type};

/// Whether `address` (`host:port`) takes a TCP connection within `timeout`. The connection closes at once.
pub async fn tcp(address: &str, timeout: Duration) -> bool {
    matches!(tokio::time::timeout(timeout, tokio::net::TcpStream::connect(address)).await, Ok(Ok(_)))
}

/// How long `address` took to answer an ICMP echo, or none when it didn't within `timeout`. Uses a datagram ICMP
/// socket, which needs no root: Linux allows it to the groups in `net.ipv4.ping_group_range`, which Docker opens to
/// everyone.
pub async fn ping(address: IpAddr, timeout: Duration) -> Result<Option<Duration>, String> {
    tokio::task::spawn_blocking(move || ping_blocking(address, timeout)).await.map_err(|error| error.to_string())?
}

fn ping_blocking(address: IpAddr, timeout: Duration) -> Result<Option<Duration>, String> {
    let IpAddr::V4(_) = address else { return Err("only IPv4 addresses are pinged".into()) };
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::ICMPV4)).map_err(|error| format!("no ICMP socket: {error}"))?;
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|elapsed| elapsed.subsec_nanos()).unwrap_or(0);
    let sequence = (std::process::id() as u16) ^ (nanos as u16);
    let mut request = vec![8, 0, 0, 0, 0x53, 0x4e, (sequence >> 8) as u8, sequence as u8];
    request.extend_from_slice(b"sentinela");
    let sum = checksum(&request);
    request[2..4].copy_from_slice(&sum.to_be_bytes());
    let sent = Instant::now();
    let deadline = sent + timeout;
    socket.send_to(&request, &SocketAddr::new(address, 0).into()).map_err(|error| format!("can't send the ping: {error}"))?;
    let mut buffer = [MaybeUninit::<u8>::uninit(); 1500];
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        socket.set_read_timeout(Some(left)).map_err(|error| error.to_string())?;
        let (length, from) = match socket.recv_from(&mut buffer) {
            Ok(received) => received,
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Ok(None),
            Err(error) => return Err(format!("can't read the answer: {error}")),
        };
        // SAFETY: recv_from wrote the first `length` bytes.
        let bytes: Vec<u8> = buffer[..length].iter().map(|byte| unsafe { byte.assume_init() }).collect();
        // macOS hands over the IP header too, Linux only the ICMP message.
        let message = match bytes.first() {
            Some(first) if first >> 4 == 4 => &bytes[usize::from(first & 0x0f) * 4..],
            _ => &bytes[..],
        };
        let from_address = from.as_socket().map(|from| from.ip());
        // An echo reply with our sequence: Linux rewrites the identifier, so only the sequence is ours to match.
        if message.len() >= 8 && message[0] == 0 && message[6..8] == request[6..8] && from_address == Some(address) {
            return Ok(Some(sent.elapsed()));
        }
    }
}

/// The Internet checksum of RFC 1071.
fn checksum(bytes: &[u8]) -> u16 {
    let mut sum: u32 = bytes.chunks(2).map(|pair| u32::from(u16::from_be_bytes([pair[0], *pair.get(1).unwrap_or(&0)]))).sum();
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}
