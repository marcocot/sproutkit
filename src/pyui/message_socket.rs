use std::io::{self, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use rustix::io::Errno;
use rustix::net::sockopt::{self, Timeout};
use rustix::net::{self, AddressFamily, SocketAddrUnix, SocketFlags, SocketType};

use crate::{Command, TransportError};

const DEFAULT_TIMEOUT: Duration = Duration::from_millis(500);
// A zero SO_SNDTIMEO means "wait forever", the opposite of what a caller asks for.
const SHORTEST_TIMEOUT: Duration = Duration::from_millis(1);

/// Sends commands to `PyUI`'s message socket, one connection per command.
#[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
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

    /// Replaces the send timeout. A timeout shorter than 1 ms, zero included,
    /// is raised to 1 ms.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout.max(SHORTEST_TIMEOUT);
        self
    }

    /// Connects, writes the command as one line and closes the connection.
    ///
    /// The connect and the write share the send timeout. A command that times
    /// out is dropped and never reaches the screen later.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::NoListener`] when `PyUI` is not listening on the
    /// port, [`TransportError::TimedOut`] when it does not take the command in
    /// time, and [`TransportError::Io`] for any other failure.
    pub fn send(&self, command: &Command) -> Result<(), TransportError> {
        let mut line = command.to_line();
        line.push('\n');
        let socket = net::socket_with(
            AddressFamily::UNIX,
            SocketType::STREAM,
            SocketFlags::CLOEXEC,
            None,
        )
        .map_err(io::Error::from)?;
        // Linux also applies SO_SNDTIMEO to a connect that waits for room in a full backlog.
        sockopt::set_socket_timeout(&socket, Timeout::Send, Some(self.timeout))
            .map_err(io::Error::from)?;
        // PyUI listens on an abstract socket named after the decimal port.
        let address = SocketAddrUnix::new_abstract_name(self.port.to_string().as_bytes())
            .map_err(io::Error::from)?;
        net::connect(&socket, &address).map_err(|errno| match errno {
            Errno::CONNREFUSED | Errno::NOENT => TransportError::NoListener { port: self.port },
            Errno::AGAIN | Errno::TIMEDOUT => TransportError::TimedOut,
            other => TransportError::Io(other.into()),
        })?;
        UnixStream::from(socket)
            .write_all(line.as_bytes())
            .map_err(|error| match error.kind() {
                ErrorKind::WouldBlock | ErrorKind::TimedOut => TransportError::TimedOut,
                _ => TransportError::Io(error),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::MessageSocket;
    use crate::pyui::test_listener::{bind_free_port, received_line};
    use crate::{Command, TransportError};
    use std::io::Read;
    use std::os::unix::net::UnixListener;
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    #[test]
    fn send_writes_one_line() {
        let (port, listener) = bind_free_port();
        MessageSocket::new(port)
            .send(&Command::Message { text: "ok".into() })
            .unwrap();
        assert_eq!(
            received_line(&listener),
            "{\"cmd\":\"MESSAGE\",\"args\":[\"ok\"]}\n"
        );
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

    fn message(text: &str) -> Command {
        Command::Message { text: text.into() }
    }

    /// Sends numbered messages until one times out and returns its number.
    fn fill_backlog(socket: &MessageSocket) -> usize {
        for number in 0..10_000 {
            let started = Instant::now();
            match socket.send(&message(&number.to_string())) {
                Ok(()) => {}
                Err(TransportError::TimedOut) => {
                    assert!(started.elapsed() < Duration::from_secs(1));
                    return number;
                }
                Err(e) => panic!("unexpected error: {e}"),
            }
        }
        panic!("backlog never filled");
    }

    fn drain(listener: &UnixListener) -> Vec<String> {
        listener.set_nonblocking(true).unwrap();
        let mut lines = Vec::new();
        while let Ok((mut stream, _)) = listener.accept() {
            stream.set_nonblocking(false).unwrap();
            let mut line = String::new();
            stream.read_to_string(&mut line).unwrap();
            lines.push(line);
        }
        lines
    }

    #[test]
    fn send_to_full_backlog_times_out() {
        let (port, _listener) = bind_free_port();
        fill_backlog(&MessageSocket::new(port).with_timeout(Duration::from_millis(100)));
    }

    #[test]
    fn a_timed_out_send_is_never_delivered_later() {
        let (port, listener) = bind_free_port();
        let socket = MessageSocket::new(port).with_timeout(Duration::from_millis(100));
        let timed_out = fill_backlog(&socket);
        let mut lines = drain(&listener);
        sleep(Duration::from_millis(300));
        lines.extend(drain(&listener));
        let stale = format!("{}\n", message(&timed_out.to_string()).to_line());
        assert!(!lines.contains(&stale), "the timed-out line arrived later");
        assert_eq!(lines.len(), timed_out);
    }

    #[test]
    fn zero_timeout_still_delivers() {
        let (port, listener) = bind_free_port();
        MessageSocket::new(port)
            .with_timeout(Duration::ZERO)
            .send(&message("ok"))
            .unwrap();
        assert_eq!(
            received_line(&listener),
            "{\"cmd\":\"MESSAGE\",\"args\":[\"ok\"]}\n"
        );
    }
}
