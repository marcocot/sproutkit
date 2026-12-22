#[cfg(target_os = "linux")]
use super::with_retries::with_retries;
use super::wrapped_lines::wrapped_lines;
#[cfg(target_os = "linux")]
use crate::{KeyRole, KeySource, Prompt, Screen, WidgetError};

const DEFAULT_COLUMNS: usize = 40;
const DEFAULT_LINES_PER_PAGE: usize = 8;

/// Text too long for one message, shown a page at a time on `MESSAGE` screens.
///
/// The text is wrapped at word boundaries, split into pages, and each page
/// ends with a `page i/n` line. Right, Down and A turn to the next page; Left
/// and Up go back. B closes it, and so does A on the last page.
///
/// The defaults, 40 columns and 8 lines a page, fit the `TrimUI` Smart Pro S
/// with spruce's default theme. Change them for other screens or themes.
///
/// ```no_run
/// # #[cfg(target_os = "linux")]
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use sproutkit::{PagedText, SpruceEnvironment};
///
/// let env = SpruceEnvironment::from_process_env()?;
/// let mut prompt = env.prompt()?;
/// let licence = "Permission is hereby granted, free of charge, to any person ...";
/// PagedText::new(licence)
///     .with_columns(48)
///     .show(&env.screen(), &mut prompt)?;
/// # Ok(())
/// # }
/// # #[cfg(not(target_os = "linux"))]
/// # fn main() {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PagedText {
    text: String,
    columns: usize,
    lines_per_page: usize,
}

impl PagedText {
    /// Prepares `text`. A newline, or a two-character `\n` as in a message,
    /// starts a new line.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            columns: DEFAULT_COLUMNS,
            lines_per_page: DEFAULT_LINES_PER_PAGE,
        }
    }

    /// Sets how many characters fit on a line. Zero is raised to 1.
    #[must_use]
    pub fn with_columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Sets how many lines of text a page holds, not counting the page line.
    /// Zero is raised to 1.
    #[must_use]
    pub fn with_lines_per_page(mut self, lines: usize) -> Self {
        self.lines_per_page = lines.max(1);
        self
    }

    /// The text of each screen, page line included. There is always at least
    /// one page.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn pages(&self) -> Vec<String> {
        let lines = wrapped_lines(&self.text, self.columns);
        let chunks: Vec<&[String]> = if lines.is_empty() {
            vec![&[]]
        } else {
            lines.chunks(self.lines_per_page).collect()
        };
        let total = chunks.len();
        chunks
            .iter()
            .enumerate()
            .map(|(index, chunk)| format!("{}\n\npage {}/{total}", chunk.join("\n"), index + 1))
            .collect()
    }

    /// Shows the first page and turns pages until the player closes the text.
    ///
    /// Without a d-pad (see [`Prompt::has_keys`]) A still turns the pages
    /// forward.
    ///
    /// # Errors
    ///
    /// Returns [`WidgetError::ListStillOpen`], before anything is shown, while
    /// an option list that timed out is still on the screen. Returns
    /// [`WidgetError::Transport`] when a page does not reach `PyUI`
    /// after three tries, and [`WidgetError::Input`] when the buttons stop
    /// delivering.
    #[cfg(target_os = "linux")]
    #[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
    pub fn show<S: KeySource>(
        &self,
        screen: &Screen,
        prompt: &mut Prompt<S>,
    ) -> Result<(), WidgetError> {
        if screen.has_open_list() {
            return Err(WidgetError::ListStillOpen);
        }
        let pages = self.pages();
        let last = pages.len() - 1;
        let mut index = 0;
        with_retries(|| screen.message(&pages[index]))?;
        loop {
            let Some(role) = prompt.next_button(None)? else {
                continue;
            };
            let turned = match role {
                KeyRole::Cancel => return Ok(()),
                KeyRole::Confirm if index == last => return Ok(()),
                KeyRole::Confirm | KeyRole::Right | KeyRole::Down if index < last => index + 1,
                KeyRole::Left | KeyRole::Up if index > 0 => index - 1,
                _ => index,
            };
            if turned != index {
                index = turned;
                with_retries(|| screen.message(&pages[index]))?;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_into_numbered_pages() {
        let text = PagedText::new("one two three four five")
            .with_columns(9)
            .with_lines_per_page(2);
        assert_eq!(
            text.pages(),
            ["one two\nthree\n\npage 1/2", "four five\n\npage 2/2"]
        );
    }

    #[test]
    fn empty_text_is_one_page() {
        assert_eq!(PagedText::new("").pages(), ["\n\npage 1/1"]);
    }

    #[test]
    fn zero_settings_are_raised_to_one() {
        let text = PagedText::new("a b").with_columns(0).with_lines_per_page(0);
        assert_eq!(text.pages(), ["a\n\npage 1/2", "b\n\npage 2/2"]);
    }

    #[test]
    fn defaults_are_40_columns_and_8_lines() {
        let text = PagedText::new("x ".repeat(20 * 9));
        let pages = text.pages();
        assert_eq!(pages.len(), 2);
        let first: Vec<&str> = pages[0].lines().collect();
        assert_eq!(first.len(), 8 + 2);
        assert_eq!(first[0].chars().count(), 39);
    }
}

#[cfg(test)]
#[cfg(target_os = "linux")]
mod show_tests {
    use super::*;
    use crate::MessageSocket;
    use crate::pyui::test_listener::bind_free_port;
    use crate::widgets::test_pad::{
        A, B, DOWN, LEFT, RIGHT, UP, key, messages, pad, without_directions,
    };
    use crate::{InputError, InputEvent};

    fn three_pages() -> PagedText {
        PagedText::new("p1\np2\np3").with_lines_per_page(1)
    }

    fn shown(
        prompt: &mut Prompt<crate::widgets::test_pad::ScriptedPad>,
    ) -> (Result<(), WidgetError>, Vec<String>) {
        let (port, listener) = bind_free_port();
        let result = three_pages().show(&Screen::new(MessageSocket::new(port)), prompt);
        (result, messages(&listener))
    }

    fn page(number: usize) -> String {
        format!("p{number}\n\npage {number}/3")
    }

    #[test]
    fn a_turns_forward_and_closes_on_the_last_page() {
        let (result, texts) = shown(&mut pad(vec![key(A), key(A), key(A)]));
        result.unwrap();
        assert_eq!(texts, [page(1), page(2), page(3)]);
    }

    #[test]
    fn the_d_pad_turns_both_ways() {
        let events: Vec<InputEvent> = vec![RIGHT, DOWN, RIGHT, LEFT, UP, LEFT, key(B)];
        let (result, texts) = shown(&mut pad(events));
        result.unwrap();
        assert_eq!(texts, [page(1), page(2), page(3), page(2), page(1)]);
    }

    #[test]
    fn b_closes_on_any_page() {
        let (result, texts) = shown(&mut pad(vec![key(B)]));
        result.unwrap();
        assert_eq!(texts, [page(1)]);
    }

    #[test]
    fn a_works_without_a_d_pad() {
        let events = vec![RIGHT, key(A), key(A), key(A)];
        let (result, texts) = shown(&mut without_directions(events));
        result.unwrap();
        assert_eq!(texts, [page(1), page(2), page(3)]);
    }

    #[test]
    fn a_disconnect_is_an_input_error() {
        let (result, _) = shown(&mut pad(vec![key(A)]));
        assert!(matches!(
            result,
            Err(WidgetError::Input(InputError::Disconnected))
        ));
    }

    #[test]
    fn no_listener_is_a_transport_error() {
        let (port, listener) = bind_free_port();
        drop(listener);
        let result =
            three_pages().show(&Screen::new(MessageSocket::new(port)), &mut pad(Vec::new()));
        assert!(matches!(result, Err(WidgetError::Transport(_))));
    }
}
