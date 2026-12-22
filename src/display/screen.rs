use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::widgets::{OpenList, OptionFolder, SelectionFile, with_retries};
use crate::{Choice, Command, MessageSocket, OptionList, TransportError, WidgetError};

const IMAGE_SIZE_PERCENT: u8 = 35;
const IMAGE_Y_PERCENT: u8 = 25;
const TEXT_Y_PERCENT: u8 = 75;

/// Shows spruce's own screens through `PyUI`'s message socket.
///
/// Clones share one `PyUI`, and so they share whether an option list is still
/// open (see [`Screen::option_list`]).
///
/// # Examples
///
/// ```no_run
/// use sproutkit::{MessageSocket, Screen};
///
/// let screen = Screen::new(MessageSocket::new(4242));
/// screen.message("Working")?;
/// screen.progress("Downloading", 42, Some("3/10"))?;
/// screen.exit_app()?;
/// # Ok::<(), sproutkit::TransportError>(())
/// ```
#[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
#[derive(Debug, Clone)]
pub struct Screen {
    socket: MessageSocket,
    selection_file: Option<PathBuf>,
    open_list: Arc<Mutex<Option<OpenList>>>,
}

impl Screen {
    /// Creates a screen that sends its commands over `socket`.
    #[must_use]
    pub fn new(socket: MessageSocket) -> Self {
        Self {
            socket,
            selection_file: None,
            open_list: Arc::default(),
        }
    }

    /// Replaces the file [`Screen::option_list`] reads the player's choice
    /// from, for tests and unusual layouts.
    ///
    /// By default it is `App/PyUI/selection.txt` under `SPROUTKIT_SDCARD`, or
    /// under `/mnt/SDCARD` when that variable is unset or empty.
    #[must_use]
    pub fn with_selection_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.selection_file = Some(path.into());
        self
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

    /// Shows a progress bar with an optional line below it.
    ///
    /// Values of `percent` above 100 are sent as 100. Send updates at a human
    /// rate, a few a second: `PyUI` draws on the same thread that takes
    /// commands. A [`TransportError::TimedOut`] only means one update was
    /// skipped, so treat it as non-fatal.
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

    /// Asks `PyUI` to exit the app.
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

    /// Shows `PyUI`'s own list and waits until the player picks an item or
    /// backs out with B.
    ///
    /// The list's JSON and images go to a private temporary folder, which is
    /// removed once the player answers. The answer is read from `PyUI`'s
    /// `selection.txt` (see [`Screen::with_selection_file`]), checked every
    /// 100 ms. `timeout` covers the whole wait; `None` waits forever.
    ///
    /// While the list is up, `PyUI` takes no other command.
    ///
    /// # After a timeout
    ///
    /// [`Choice::TimedOut`] does not close the list: it stays on the screen
    /// until the player answers it, and its answer still belongs to it. Until
    /// then the screen, and every clone of it:
    ///
    /// - refuses another list with [`WidgetError::ListStillOpen`], so the old
    ///   list's answer can never be read as the new one's;
    /// - refuses [`PagedText`](crate::PagedText) and
    ///   [`NumberPicker`](crate::NumberPicker) the same way, since the player's
    ///   buttons still move the list;
    /// - still sends plain commands such as [`Screen::message`], which `PyUI`
    ///   draws only after the list is answered (or drops, see
    ///   [`TransportError::TimedOut`]).
    ///
    /// Call [`Screen::wait_for_open_list`] to keep waiting for the answer.
    /// [`Screen::has_open_list`] tells whether one is pending.
    ///
    /// The buttons pressed in the list also reach the app's input device. A
    /// [`Prompt`](crate::Prompt) drops them when it next asks.
    ///
    /// ```no_run
    /// use sproutkit::{Choice, MessageSocket, OptionItem, OptionList, Screen};
    ///
    /// let screen = Screen::new(MessageSocket::new(50980));
    /// let list = OptionList::new([
    ///     OptionItem::new("Sync now").with_description("Download what changed"),
    ///     OptionItem::new("Settings"),
    /// ])?;
    /// match screen.option_list(&list, None)? {
    ///     Choice::Picked(0) => { /* sync */ }
    ///     Choice::Picked(_) => { /* settings */ }
    ///     _ => { /* backed out */ }
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`WidgetError::ListStillOpen`] while an earlier list is open,
    /// [`WidgetError::Io`] when the folder cannot be written or the selection
    /// cannot be read, [`WidgetError::Transport`] when the list does not reach
    /// `PyUI` after three tries, and [`WidgetError::UnexpectedSelection`] when
    /// `selection.txt` holds neither an item nor `EXIT`.
    pub fn option_list(
        &self,
        list: &OptionList,
        timeout: Option<Duration>,
    ) -> Result<Choice, WidgetError> {
        let deadline = timeout.map(|limit| Instant::now() + limit);
        let mut open = self.lock_open_list();
        if open.is_some() {
            return Err(WidgetError::ListStillOpen);
        }
        let selection = self
            .selection_file
            .clone()
            .map_or_else(SelectionFile::on_card, SelectionFile::new);
        let folder = OptionFolder::create(list)?;
        selection.clear()?;
        let path = folder.json_path();
        with_retries(|| self.send(&Command::OptionList { path: path.clone() }))?;
        *open = Some(OpenList::new(folder, selection, list.items().len()));
        answer(&mut open, deadline)
    }

    /// Keeps waiting for the answer to the option list that timed out, and
    /// returns it.
    ///
    /// A [`Choice::Picked`] index refers to that list. Another
    /// [`Choice::TimedOut`] leaves it open again. Once it is answered, its
    /// files are removed and a new list can be shown.
    ///
    /// # Errors
    ///
    /// Returns [`WidgetError::NoOpenList`] when no list is open, and otherwise
    /// the errors of [`Screen::option_list`] that come after sending.
    pub fn wait_for_open_list(&self, timeout: Option<Duration>) -> Result<Choice, WidgetError> {
        let deadline = timeout.map(|limit| Instant::now() + limit);
        answer(&mut self.lock_open_list(), deadline)
    }

    /// Returns whether an option list that timed out is still waiting for the
    /// player.
    #[must_use]
    pub fn has_open_list(&self) -> bool {
        self.lock_open_list().is_some()
    }

    fn lock_open_list(&self) -> MutexGuard<'_, Option<OpenList>> {
        // The guarded value stays consistent even if a holder panicked.
        self.open_list
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

// Waits for the open list's answer; the list stays open when it times out.
fn answer(open: &mut Option<OpenList>, deadline: Option<Instant>) -> Result<Choice, WidgetError> {
    let Some(list) = open.as_ref() else {
        return Err(WidgetError::NoOpenList);
    };
    let Some(value) = list.wait(deadline)? else {
        return Ok(Choice::TimedOut);
    };
    open.take().ok_or(WidgetError::NoOpenList)?.choice(value)
}

#[cfg(test)]
mod tests {
    use super::Screen;
    use crate::MessageSocket;
    use crate::pyui::test_listener::{bind_free_port, received_line};
    use std::path::Path;

    fn sent_line(action: impl FnOnce(&Screen)) -> String {
        let (port, listener) = bind_free_port();
        action(&Screen::new(MessageSocket::new(port)));
        received_line(&listener)
    }

    #[test]
    fn progress_sends_progress_bar() {
        let line = sent_line(|s| s.progress("Downloading", 42, Some("3/10")).unwrap());
        assert_eq!(
            line,
            "{\"cmd\":\"TEXT_WITH_PERCENTAGE_BAR\",\"args\":[\"Downloading\",\"42\",\"3/10\"]}\n"
        );
    }

    #[test]
    fn counts_sends_counts() {
        let line = sent_line(|s| s.counts("Games", 3, 20, None).unwrap());
        assert_eq!(
            line,
            "{\"cmd\":\"TEXT_WITH_COUNTS\",\"args\":[\"Games\",\"3\",\"20\"]}\n"
        );
    }

    #[test]
    fn image_and_text_uses_spruce_defaults() {
        let line = sent_line(|s| s.image_and_text(Path::new("/a/b.png"), "Hello").unwrap());
        assert_eq!(
            line,
            "{\"cmd\":\"IMAGE_AND_TEXT\",\"args\":[\"/a/b.png\",\"Hello\",\"35\",\"25\",\"75\"]}\n"
        );
    }

    #[test]
    fn message_sends_message() {
        assert_eq!(
            sent_line(|s| s.message("ok").unwrap()),
            "{\"cmd\":\"MESSAGE\",\"args\":[\"ok\"]}\n"
        );
    }

    #[test]
    fn render_image_sends_render_image() {
        assert_eq!(
            sent_line(|s| s.render_image(Path::new("/x.png")).unwrap()),
            "{\"cmd\":\"RENDER_IMAGE\",\"args\":[\"/x.png\"]}\n"
        );
    }

    #[test]
    fn exit_app_sends_exit_app() {
        assert_eq!(
            sent_line(|s| s.exit_app().unwrap()),
            "{\"cmd\":\"EXIT_APP\",\"args\":[]}\n"
        );
    }
}
