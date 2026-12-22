use std::path::{Path, PathBuf};

use super::escaped_text::escape;

/// A screen or update that spruce's `PyUI` can show.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Command {
    /// A full-screen message with centred text.
    Message {
        /// The text to show. A `\n` starts a new line.
        text: String,
    },
    /// An image with a caption underneath.
    ImageAndText {
        /// Image file to display.
        image: PathBuf,
        /// Caption shown with the image.
        text: String,
        /// Image size as a percentage of the screen.
        size_percent: u8,
        /// Vertical position of the image, as a percentage of the screen height.
        image_y_percent: u8,
        /// Vertical position of the caption, as a percentage of the screen height.
        text_y_percent: u8,
    },
    /// A progress bar with a caption. Percentages above 100 are sent as 100.
    ProgressBar {
        /// Caption above the bar.
        text: String,
        /// How far along the bar is, from 0 to 100.
        percent: u8,
        /// Optional line of text below the bar.
        bottom_text: Option<String>,
        /// Name of the `PyUI` screen to draw the bar on. An empty name is left
        /// out, as spruce does.
        screen: Option<String>,
    },
    /// A progress screen that counts items, such as "3 of 20".
    Counts {
        /// Caption above the counter.
        text: String,
        /// Items done so far.
        current: u64,
        /// Total number of items.
        total: u64,
        /// Optional line of text below the counter.
        bottom_text: Option<String>,
        /// Name of the `PyUI` screen to draw the counter on. An empty name is
        /// left out, as spruce does.
        screen: Option<String>,
    },
    /// Draws an image file on the screen by itself.
    RenderImage {
        /// Image file to display.
        path: PathBuf,
    },
    /// Closes the screen `PyUI` is showing for this app.
    ExitApp,
    /// Shows `PyUI`'s own list of options, read from a JSON file.
    ///
    /// `PyUI` stops taking commands until the player picks an option or backs
    /// out, and writes the result to its `selection.txt`. Most apps want
    /// [`Screen::option_list`](crate::Screen::option_list), which writes the
    /// file and reads the result back.
    OptionList {
        /// The JSON file that describes the options.
        path: PathBuf,
    },
}

fn path_arg(path: &Path) -> String {
    escape(&path.to_string_lossy())
}

fn line(cmd: &str, args: &[String]) -> String {
    let quoted: Vec<String> = args.iter().map(|arg| format!("\"{arg}\"")).collect();
    format!("{{\"cmd\":\"{cmd}\",\"args\":[{}]}}", quoted.join(","))
}

impl Command {
    /// The JSON line `PyUI` expects for this command, without the trailing newline.
    #[must_use]
    pub fn to_line(&self) -> String {
        match self {
            Self::Message { text } => line("MESSAGE", &[escape(text)]),
            Self::ImageAndText {
                image,
                text,
                size_percent,
                image_y_percent,
                text_y_percent,
            } => line(
                "IMAGE_AND_TEXT",
                &[
                    path_arg(image),
                    escape(text),
                    size_percent.to_string(),
                    image_y_percent.to_string(),
                    text_y_percent.to_string(),
                ],
            ),
            Self::ProgressBar {
                text,
                percent,
                bottom_text,
                screen,
            } => {
                let mut args = vec![escape(text), (*percent).min(100).to_string()];
                push_optional_tail(&mut args, bottom_text.as_deref(), screen.as_deref());
                line("TEXT_WITH_PERCENTAGE_BAR", &args)
            }
            Self::Counts {
                text,
                current,
                total,
                bottom_text,
                screen,
            } => {
                let mut args = vec![escape(text), current.to_string(), total.to_string()];
                push_optional_tail(&mut args, bottom_text.as_deref(), screen.as_deref());
                line("TEXT_WITH_COUNTS", &args)
            }
            Self::RenderImage { path } => line("RENDER_IMAGE", &[path_arg(path)]),
            Self::ExitApp => line("EXIT_APP", &[]),
            Self::OptionList { path } => line("OPTION_LIST", &[path_arg(path)]),
        }
    }
}

// The bottom text slot must be filled (empty) whenever a screen follows it.
// spruce sends no screen when it is empty, so neither do we.
fn push_optional_tail(args: &mut Vec<String>, bottom: Option<&str>, screen: Option<&str>) {
    let screen = screen.filter(|screen| !screen.is_empty());
    if bottom.is_some() || screen.is_some() {
        args.push(escape(bottom.unwrap_or_default()));
    }
    if let Some(screen) = screen {
        args.push(escape(screen));
    }
}

#[cfg(test)]
mod tests {
    use super::Command;
    use std::path::PathBuf;

    fn bar(percent: u8, bottom: Option<&str>, screen: Option<&str>) -> String {
        Command::ProgressBar {
            text: "Downloading".into(),
            percent,
            bottom_text: bottom.map(Into::into),
            screen: screen.map(Into::into),
        }
        .to_line()
    }

    fn counts(bottom: Option<&str>, screen: Option<&str>) -> String {
        Command::Counts {
            text: "Games".into(),
            current: 3,
            total: 20,
            bottom_text: bottom.map(Into::into),
            screen: screen.map(Into::into),
        }
        .to_line()
    }

    #[test]
    fn message() {
        let command = Command::Message {
            text: "Café done\\n2 games".into(),
        };
        assert_eq!(
            command.to_line(),
            r#"{"cmd":"MESSAGE","args":["Café done\n2 games"]}"#
        );
    }

    #[test]
    fn image_and_text() {
        let command = Command::ImageAndText {
            image: PathBuf::from("/a/b.png"),
            text: "Hello".into(),
            size_percent: 50,
            image_y_percent: 20,
            text_y_percent: 80,
        };
        assert_eq!(
            command.to_line(),
            r#"{"cmd":"IMAGE_AND_TEXT","args":["/a/b.png","Hello","50","20","80"]}"#
        );
    }

    #[test]
    fn progress_bar_forms() {
        assert_eq!(
            bar(40, None, None),
            r#"{"cmd":"TEXT_WITH_PERCENTAGE_BAR","args":["Downloading","40"]}"#
        );
        assert_eq!(
            bar(40, Some("below"), None),
            r#"{"cmd":"TEXT_WITH_PERCENTAGE_BAR","args":["Downloading","40","below"]}"#
        );
        assert_eq!(
            bar(40, Some("below"), Some("main")),
            r#"{"cmd":"TEXT_WITH_PERCENTAGE_BAR","args":["Downloading","40","below","main"]}"#
        );
        assert_eq!(
            bar(40, None, Some("main")),
            r#"{"cmd":"TEXT_WITH_PERCENTAGE_BAR","args":["Downloading","40","","main"]}"#
        );
    }

    #[test]
    fn empty_screen_is_left_out() {
        assert_eq!(
            bar(40, Some("below"), Some("")),
            r#"{"cmd":"TEXT_WITH_PERCENTAGE_BAR","args":["Downloading","40","below"]}"#
        );
        assert_eq!(
            bar(40, None, Some("")),
            r#"{"cmd":"TEXT_WITH_PERCENTAGE_BAR","args":["Downloading","40"]}"#
        );
        assert_eq!(
            counts(Some("below"), Some("")),
            r#"{"cmd":"TEXT_WITH_COUNTS","args":["Games","3","20","below"]}"#
        );
    }

    #[test]
    fn progress_bar_clamps_to_100() {
        assert_eq!(
            bar(137, None, None),
            r#"{"cmd":"TEXT_WITH_PERCENTAGE_BAR","args":["Downloading","100"]}"#
        );
    }

    #[test]
    fn counts_forms() {
        assert_eq!(
            counts(None, None),
            r#"{"cmd":"TEXT_WITH_COUNTS","args":["Games","3","20"]}"#
        );
        assert_eq!(
            counts(Some("below"), None),
            r#"{"cmd":"TEXT_WITH_COUNTS","args":["Games","3","20","below"]}"#
        );
        assert_eq!(
            counts(None, Some("main")),
            r#"{"cmd":"TEXT_WITH_COUNTS","args":["Games","3","20","","main"]}"#
        );
        assert_eq!(
            counts(Some("below"), Some("main")),
            r#"{"cmd":"TEXT_WITH_COUNTS","args":["Games","3","20","below","main"]}"#
        );
    }

    #[test]
    fn render_image() {
        let command = Command::RenderImage {
            path: PathBuf::from("/x.png"),
        };
        assert_eq!(
            command.to_line(),
            r#"{"cmd":"RENDER_IMAGE","args":["/x.png"]}"#
        );
    }

    #[test]
    fn option_list() {
        let command = Command::OptionList {
            path: PathBuf::from("/tmp/my list/options.json"),
        };
        assert_eq!(
            command.to_line(),
            r#"{"cmd":"OPTION_LIST","args":["/tmp/my list/options.json"]}"#
        );
    }

    #[test]
    fn exit_app() {
        assert_eq!(
            Command::ExitApp.to_line(),
            r#"{"cmd":"EXIT_APP","args":[]}"#
        );
    }
}
