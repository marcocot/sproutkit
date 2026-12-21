use std::path::Path;

use crate::{Command, MessageSocket, TransportError};

const IMAGE_SIZE_PERCENT: u8 = 35;
const IMAGE_Y_PERCENT: u8 = 25;
const TEXT_Y_PERCENT: u8 = 75;

/// Shows spruce's own screens through `PyUI`'s message socket.
///
/// # Examples
///
/// ```no_run
/// use sproutkit::{MessageSocket, Screen};
///
/// let screen = Screen::new(MessageSocket::new(4242));
/// screen.message("Sto lavorando")?;
/// screen.progress("Scarico", 42, Some("3/10"))?;
/// screen.exit_app()?;
/// # Ok::<(), sproutkit::TransportError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Screen {
    socket: MessageSocket,
}

impl Screen {
    /// Creates a screen that sends its commands over `socket`.
    #[must_use]
    pub fn new(socket: MessageSocket) -> Self {
        Self { socket }
    }

    /// Sends any command, for screen ids or image geometry the other methods do not cover.
    ///
    /// # Errors
    ///
    /// Returns the [`TransportError`] of the underlying send.
    pub fn send(&self, command: &Command) -> Result<(), TransportError> {
        self.socket.send(command)
    }

    /// Shows a full-screen message.
    ///
    /// # Errors
    ///
    /// Returns the [`TransportError`] of the underlying send.
    pub fn message(&self, text: &str) -> Result<(), TransportError> {
        self.send(&Command::Message { text: text.into() })
    }

    /// Shows an image with a caption, using spruce's default size and positions.
    ///
    /// # Errors
    ///
    /// Returns the [`TransportError`] of the underlying send.
    pub fn image_and_text(&self, image: &Path, text: &str) -> Result<(), TransportError> {
        self.send(&Command::ImageAndText {
            image: image.to_path_buf(),
            text: text.into(),
            size_percent: IMAGE_SIZE_PERCENT,
            image_y_percent: IMAGE_Y_PERCENT,
            text_y_percent: TEXT_Y_PERCENT,
        })
    }

    /// Shows a progress bar, from 0 to 100 percent, with an optional line below it.
    ///
    /// # Errors
    ///
    /// Returns the [`TransportError`] of the underlying send.
    pub fn progress(
        &self,
        text: &str,
        percent: u8,
        bottom_text: Option<&str>,
    ) -> Result<(), TransportError> {
        self.send(&Command::ProgressBar {
            text: text.into(),
            percent,
            bottom_text: bottom_text.map(Into::into),
            screen: None,
        })
    }

    /// Shows a counter such as "3 of 20", with an optional line below it.
    ///
    /// # Errors
    ///
    /// Returns the [`TransportError`] of the underlying send.
    pub fn counts(
        &self,
        text: &str,
        current: u64,
        total: u64,
        bottom_text: Option<&str>,
    ) -> Result<(), TransportError> {
        self.send(&Command::Counts {
            text: text.into(),
            current,
            total,
            bottom_text: bottom_text.map(Into::into),
            screen: None,
        })
    }

    /// Draws an image file on the screen by itself.
    ///
    /// # Errors
    ///
    /// Returns the [`TransportError`] of the underlying send.
    pub fn render_image(&self, path: &Path) -> Result<(), TransportError> {
        self.send(&Command::RenderImage {
            path: path.to_path_buf(),
        })
    }

    /// Closes the screen `PyUI` is showing for this app.
    ///
    /// `PyUI` ignores this when it hosts the messages itself, that is when
    /// `PYUI_HOSTS_MESSAGES` is set.
    ///
    /// # Errors
    ///
    /// Returns the [`TransportError`] of the underlying send.
    pub fn exit_app(&self) -> Result<(), TransportError> {
        self.send(&Command::ExitApp)
    }
}

#[cfg(test)]
mod tests {
    use super::Screen;
    use crate::MessageSocket;
    use std::io::Read;
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener};
    use std::path::Path;
    use std::sync::atomic::{AtomicU16, Ordering};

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

    fn sent_line(action: impl FnOnce(&Screen)) -> String {
        let (port, listener) = bind_free_port();
        action(&Screen::new(MessageSocket::new(port)));
        let (mut stream, _) = listener.accept().unwrap();
        let mut received = String::new();
        stream.read_to_string(&mut received).unwrap();
        received
    }

    #[test]
    fn progress_sends_progress_bar() {
        let line = sent_line(|s| s.progress("Scarico", 42, Some("3/10")).unwrap());
        assert_eq!(
            line,
            "{\"cmd\":\"TEXT_WITH_PERCENTAGE_BAR\",\"args\":[\"Scarico\",\"42\",\"3/10\"]}\n"
        );
    }

    #[test]
    fn counts_sends_counts() {
        let line = sent_line(|s| s.counts("Giochi", 3, 20, None).unwrap());
        assert_eq!(
            line,
            "{\"cmd\":\"TEXT_WITH_COUNTS\",\"args\":[\"Giochi\",\"3\",\"20\"]}\n"
        );
    }

    #[test]
    fn image_and_text_uses_spruce_defaults() {
        let line = sent_line(|s| s.image_and_text(Path::new("/a/b.png"), "Ciao").unwrap());
        assert_eq!(
            line,
            "{\"cmd\":\"IMAGE_AND_TEXT\",\"args\":[\"/a/b.png\",\"Ciao\",\"35\",\"25\",\"75\"]}\n"
        );
    }

    #[test]
    fn message_render_image_and_exit_app() {
        assert_eq!(
            sent_line(|s| s.message("ok").unwrap()),
            "{\"cmd\":\"MESSAGE\",\"args\":[\"ok\"]}\n"
        );
        assert_eq!(
            sent_line(|s| s.render_image(Path::new("/x.png")).unwrap()),
            "{\"cmd\":\"RENDER_IMAGE\",\"args\":[\"/x.png\"]}\n"
        );
        assert_eq!(
            sent_line(|s| s.exit_app().unwrap()),
            "{\"cmd\":\"EXIT_APP\",\"args\":[]}\n"
        );
    }
}
