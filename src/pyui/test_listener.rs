use std::io::Read;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener};
use std::sync::atomic::{AtomicU16, Ordering};

static NEXT: AtomicU16 = AtomicU16::new(0);

pub(crate) fn bind_free_port() -> (u16, UnixListener) {
    loop {
        let offset = NEXT.fetch_add(97, Ordering::Relaxed);
        let seed = u16::try_from(std::process::id() % 20000).unwrap_or(0);
        let port = 40000 + (seed.wrapping_add(offset) % 20000);
        let addr = SocketAddr::from_abstract_name(port.to_string()).unwrap();
        match UnixListener::bind_addr(&addr) {
            Ok(listener) => return (port, listener),
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {}
            Err(e) => panic!("bind failed: {e}"),
        }
    }
}

pub(crate) fn received_line(listener: &UnixListener) -> String {
    let (mut stream, _) = listener.accept().unwrap();
    let mut received = String::new();
    stream.read_to_string(&mut received).unwrap();
    received
}
