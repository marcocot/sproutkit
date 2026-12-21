//! Abstract-socket listeners that stand in for `PyUI`'s message port.

use std::io::{ErrorKind, Read};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener};
use std::sync::atomic::{AtomicU16, Ordering};
use std::time::{Duration, Instant};

static NEXT: AtomicU16 = AtomicU16::new(0);

pub fn bind_free_port() -> (u16, UnixListener) {
    loop {
        let offset = NEXT.fetch_add(97, Ordering::Relaxed);
        let seed = u16::try_from(std::process::id() % 20000).unwrap_or(0);
        let port = 40000 + (seed.wrapping_add(offset) % 20000);
        let address = SocketAddr::from_abstract_name(port.to_string()).unwrap();
        match UnixListener::bind_addr(&address) {
            Ok(listener) => {
                listener.set_nonblocking(true).unwrap();
                return (port, listener);
            }
            Err(error) if error.kind() == ErrorKind::AddrInUse => {}
            Err(error) => panic!("bind failed: {error}"),
        }
    }
}

/// Reads the one connection the sender made, to its end.
pub fn received_bytes(listener: &UnixListener) -> Vec<u8> {
    let started = Instant::now();
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                assert!(
                    started.elapsed() < Duration::from_secs(5),
                    "nothing was sent"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(error) => panic!("accept failed: {error}"),
        }
    };
    stream.set_nonblocking(false).unwrap();
    let mut received = Vec::new();
    stream.read_to_end(&mut received).unwrap();
    received
}
