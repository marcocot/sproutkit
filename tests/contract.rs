//! Proves the bytes sproutkit sends equal the bytes spruce's own shell functions send.
//!
//! Needs a fetched `helperFunctions.sh` (see `tests/contract/fetch-spruce.sh`) in
//! `SPROUTKIT_SPRUCE_HELPERS`, plus `busybox` and `python3` on `PATH`.
#![cfg(target_os = "linux")]

mod common;

use std::path::{Path, PathBuf};
use std::process::Command as Process;
use std::sync::atomic::{AtomicUsize, Ordering};

use sproutkit::{Command, MessageSocket};

const TEXTS: [&str; 9] = [
    "plain",
    "ends with a newline\n",
    "two lines\\nsecond line",
    "C:\\new",
    "she said \"hello\"",
    "tab\there",
    "carriage\rreturn\r\n",
    "caf\u{e9} and na\u{ef}ve",
    "back\\slash and \"quotes\" and caf\u{e9}\\n",
];

static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);

const IMAGE: &str = "/mnt/SDCARD/App/My App/icon.png";

const MESSAGE: &str = r#". "$EXTRACTED"; display_message "$(printf '{"cmd":"MESSAGE","args":["%s"]}' "$(json_escape "$1")")""#;
const IMAGE_ABRIDGED: &str = r#". "$EXTRACTED"; display_image_and_text "$1" "$2""#;
const IMAGE_FULL: &str = r#". "$EXTRACTED"; display_image_and_text "$1" 50 10 "$2" 80"#;
// spruce has no helper for RENDER_IMAGE; this is the call `App/RandomGame/launch.sh` makes.
const RENDER_IMAGE: &str = r#". "$EXTRACTED"; display_message "$(printf '{"cmd":"RENDER_IMAGE","args":["%s"]}' "$(json_escape "$1")")""#;
const OPTION_LIST: &str = r#". "$EXTRACTED"; display_option_list "$1""#;
const BAR_TWO: &str = r#". "$EXTRACTED"; display_text_with_percentage_bar "$1" 42"#;
const BAR_THREE: &str = r#". "$EXTRACTED"; display_text_with_percentage_bar "$1" 42 "$2""#;
const BAR_EMPTY_SCREEN: &str =
    r#". "$EXTRACTED"; display_text_with_percentage_bar "$1" 42 "$2" """#;
const BAR_FOUR: &str =
    r#". "$EXTRACTED"; display_text_with_percentage_bar "$1" 42 "$2" otaDownload"#;

fn helpers() -> Option<PathBuf> {
    let Some(path) = std::env::var_os("SPROUTKIT_SPRUCE_HELPERS") else {
        println!("skipped: SPROUTKIT_SPRUCE_HELPERS is not set");
        return None;
    };
    Some(PathBuf::from(path))
}

fn require_tool(name: &str) {
    let found = Process::new(name).arg("--help").output().is_ok();
    assert!(
        found,
        "{name} is required for the contract tests: install it and retry"
    );
}

fn extracted_functions(helpers: &Path) -> PathBuf {
    let output = Process::new("sh")
        .arg("tests/contract/extract.sh")
        .arg(helpers)
        .output()
        .unwrap();
    assert!(output.status.success(), "extract.sh failed");
    let path = std::env::temp_dir().join(format!(
        "sproutkit-contract-{}-{}.sh",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, output.stdout).unwrap();
    path
}

fn spruce_bytes(extracted: &Path, script: &str, args: &[&str]) -> Vec<u8> {
    let (port, listener) = common::bind_free_port();
    let output = Process::new("busybox")
        .args(["sh", "-c", script, "sh"])
        .args(args)
        .env("EXTRACTED", extracted)
        .env("PYUI_MESSAGE_PORT", port.to_string())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "spruce's function failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    common::received_bytes(&listener)
}

fn crate_bytes(command: &Command) -> Vec<u8> {
    let (port, listener) = common::bind_free_port();
    MessageSocket::new(port).send(command).unwrap();
    common::received_bytes(&listener)
}

fn assert_same(extracted: &Path, script: &str, args: &[&str], command: &Command) {
    let spruce = spruce_bytes(extracted, script, args);
    let ours = crate_bytes(command);
    assert_eq!(
        String::from_utf8_lossy(&ours),
        String::from_utf8_lossy(&spruce),
        "bytes differ for args {args:?}"
    );
    assert_eq!(ours, spruce, "bytes differ for args {args:?}");
}

struct RemoveOnDrop(PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn with_spruce(check: impl Fn(&Path)) {
    let Some(helpers) = helpers() else { return };
    require_tool("busybox");
    require_tool("python3");
    let extracted = RemoveOnDrop(extracted_functions(&helpers));
    check(&extracted.0);
}

#[test]
#[ignore = "needs SPROUTKIT_SPRUCE_HELPERS"]
fn message_matches_spruce() {
    with_spruce(|extracted| {
        for text in TEXTS {
            let command = Command::Message { text: text.into() };
            assert_same(extracted, MESSAGE, &[text], &command);
        }
    });
}

#[test]
#[ignore = "needs SPROUTKIT_SPRUCE_HELPERS"]
fn abridged_image_and_text_matches_spruce() {
    with_spruce(|extracted| {
        for text in TEXTS {
            let command = Command::ImageAndText {
                image: IMAGE.into(),
                text: text.into(),
                size_percent: 35,
                image_y_percent: 25,
                text_y_percent: 75,
            };
            assert_same(extracted, IMAGE_ABRIDGED, &[IMAGE, text], &command);
        }
    });
}

#[test]
#[ignore = "needs SPROUTKIT_SPRUCE_HELPERS"]
fn full_image_and_text_matches_spruce() {
    with_spruce(|extracted| {
        for text in TEXTS {
            let command = Command::ImageAndText {
                image: IMAGE.into(),
                text: text.into(),
                size_percent: 50,
                image_y_percent: 10,
                text_y_percent: 80,
            };
            assert_same(extracted, IMAGE_FULL, &[IMAGE, text], &command);
        }
    });
}

#[test]
#[ignore = "needs SPROUTKIT_SPRUCE_HELPERS"]
fn progress_bar_matches_spruce() {
    with_spruce(|extracted| {
        for text in TEXTS {
            let two = Command::ProgressBar {
                text: text.into(),
                percent: 42,
                bottom_text: None,
                screen: None,
            };
            assert_same(extracted, BAR_TWO, &[text], &two);

            let three = Command::ProgressBar {
                text: text.into(),
                percent: 42,
                bottom_text: Some(text.into()),
                screen: None,
            };
            assert_same(extracted, BAR_THREE, &[text, text], &three);

            let four = Command::ProgressBar {
                text: text.into(),
                percent: 42,
                bottom_text: Some(text.into()),
                screen: Some("otaDownload".into()),
            };
            assert_same(extracted, BAR_FOUR, &[text, text], &four);

            let empty_screen = Command::ProgressBar {
                text: text.into(),
                percent: 42,
                bottom_text: Some(text.into()),
                screen: Some(String::new()),
            };
            assert_same(extracted, BAR_EMPTY_SCREEN, &[text, text], &empty_screen);
        }
    });
}

#[test]
#[ignore = "needs SPROUTKIT_SPRUCE_HELPERS"]
fn render_image_matches_spruce() {
    with_spruce(|extracted| {
        for path in std::iter::once(IMAGE).chain(TEXTS) {
            let command = Command::RenderImage { path: path.into() };
            assert_same(extracted, RENDER_IMAGE, &[path], &command);
        }
    });
}

#[test]
#[ignore = "needs SPROUTKIT_SPRUCE_HELPERS"]
fn option_list_matches_spruce() {
    with_spruce(|extracted| {
        for path in std::iter::once("/tmp/sproutkit-options/options.json").chain(TEXTS) {
            let command = Command::OptionList { path: path.into() };
            assert_same(extracted, OPTION_LIST, &[path], &command);
        }
    });
}

#[test]
fn option_list_line_is_pinned() {
    let command = Command::OptionList {
        path: "/tmp/sproutkit-options/options.json".into(),
    };
    assert_eq!(
        command.to_line(),
        r#"{"cmd":"OPTION_LIST","args":["/tmp/sproutkit-options/options.json"]}"#
    );
}
