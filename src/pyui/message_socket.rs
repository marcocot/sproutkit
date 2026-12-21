use std::io::{self, ErrorKind, Write};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::{Command, TransportError};

const DEFAULT_TIMEOUT: Duration = Duration::from_millis(500);

/// Sends commands to `PyUI`'s message socket, one connection per command.
#[derive(Debug, Clone)]
pub struct MessageSocket {
    port: u16,
    timeout: Duration,
}

impl MessageSocket {
    /// Targets the socket `PyUI` opened for `port`, with a 500 ms send timeout.
    #[must_use]
    pub fn new(port: u16) -> Self {
        Self {
            port,
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// Replaces the send timeout, which must be non-zero.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Connects, writes the command as one line and closes the connection.
    ///
    /// The whole attempt, connect included, gives up after the send timeout.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::NoListener`] when `PyUI` is not listening on the
    /// port, and [`TransportError::Io`] for any other failure, including a timeout.
    pub fn send(&self, command: &Command) -> Result<(), TransportError> {
        let port = self.port;
        let timeout = self.timeout;
        let mut line = command.to_line();
        line.push('\n');
        let (done, outcome) = mpsc::channel();
        // A connect to a listener with a full backlog blocks and std cannot bound it.
        // The worker is detached: if it is stuck it ends once the backlog frees or the process exits.
        thread::spawn(move || {
            let _ = done.send(deliver(port, timeout, &line));
        });
        match outcome.recv_timeout(self.timeout) {
            Ok(result) => result,
            Err(_) => Err(TransportError::Io(io::Error::new(
                ErrorKind::TimedOut,
                "timed out sending to PyUI",
            ))),
        }
    }
}

fn deliver(port: u16, timeout: Duration, line: &str) -> Result<(), TransportError> {
    // PyUI listens on an abstract socket named after the decimal port.
    let address = SocketAddr::from_abstract_name(port.to_string())?;
    let mut stream = UnixStream::connect_addr(&address).map_err(|error| match error.kind() {
        ErrorKind::ConnectionRefused | ErrorKind::NotFound => TransportError::NoListener { port },
        _ => TransportError::Io(error),
    })?;
    stream.set_write_timeout(Some(timeout))?;
    stream.write_all(line.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::MessageSocket;
    use crate::{Command, TransportError};
    use std::io::Read;
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener};
    use std::sync::atomic::{AtomicU16, Ordering};
    use std::time::{Duration, Instant};

    static NEXT: AtomicU16 = AtomicU16::new(0);

    fn bind_free_port() -> (u16, UnixListener) {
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

    #[test]
    fn send_writes_one_line() {
        let (port, listener) = bind_free_port();
        MessageSocket::new(port)
            .send(&Command::Message { text: "ok".into() })
            .unwrap();
        let (mut stream, _) = listener.accept().unwrap();
        let mut received = Vec::new();
        stream.read_to_end(&mut received).unwrap();
        assert_eq!(received, b"{\"cmd\":\"MESSAGE\",\"args\":[\"ok\"]}\n");
    }

    #[test]
    fn send_without_listener_is_no_listener() {
        let (port, listener) = bind_free_port();
        drop(listener);
        let started = Instant::now();
        let err = MessageSocket::new(port)
            .with_timeout(Duration::from_millis(500))
            .send(&Command::Message { text: "ok".into() })
            .unwrap_err();
        assert!(matches!(err, TransportError::NoListener { port: p } if p == port));
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn send_to_full_backlog_times_out() {
        let (port, _listener) = bind_free_port();
        let socket = MessageSocket::new(port).with_timeout(Duration::from_millis(100));
        for _ in 0..10_000 {
            let started = Instant::now();
            match socket.send(&Command::Message { text: "ok".into() }) {
                Ok(()) => {}
                Err(TransportError::Io(e)) if e.kind() == std::io::ErrorKind::TimedOut => {
                    assert!(started.elapsed() < Duration::from_secs(1));
                    return;
                }
                Err(e) => panic!("unexpected error: {e}"),
            }
        }
        panic!("backlog never filled");
    }
}
