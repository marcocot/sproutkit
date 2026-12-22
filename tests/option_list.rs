//! Shows option lists to a stand-in for `PyUI` that reads the JSON and writes the selection.
#![cfg(target_os = "linux")]

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use sproutkit::{
    Choice, InputError, KeyPress, KeySet, KeySource, MessageSocket, NumberPicker, OptionItem,
    OptionList, PagedText, Prompt, Screen, WidgetError,
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "sproutkit-option-list-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn selection(&self) -> PathBuf {
        self.root.join("selection.txt")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// What the stand-in saw when the list arrived.
struct Shown {
    json_path: PathBuf,
    json: String,
    images: Vec<String>,
    stale_selection_was_gone: bool,
    /// The port, still bound, so later sends can be counted.
    listener: std::os::unix::net::UnixListener,
}

/// Plays `PyUI`: takes the `OPTION_LIST` line, reads the files, then writes `answer`.
fn pyui(
    port_listener: std::os::unix::net::UnixListener,
    selection: PathBuf,
    answer: Option<&'static str>,
) -> thread::JoinHandle<Shown> {
    thread::spawn(move || {
        let line = String::from_utf8(common::received_bytes(&port_listener)).unwrap();
        let path = line
            .strip_prefix("{\"cmd\":\"OPTION_LIST\",\"args\":[\"")
            .and_then(|rest| rest.strip_suffix("\"]}\n"))
            .unwrap_or_else(|| panic!("not an OPTION_LIST line: {line:?}"));
        let json_path = PathBuf::from(path);
        let json = fs::read_to_string(&json_path).unwrap();
        let mut images: Vec<String> = fs::read_dir(json_path.parent().unwrap().join("Imgs"))
            .map(|entries| {
                entries
                    .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        images.sort();
        let stale_selection_was_gone = !selection.exists();
        if let Some(answer) = answer {
            // PyUI creates the file before it writes the value.
            fs::write(&selection, "").unwrap();
            thread::sleep(Duration::from_millis(150));
            fs::write(&selection, answer).unwrap();
        }
        Shown {
            json_path,
            json,
            images,
            stale_selection_was_gone,
            listener: port_listener,
        }
    })
}

fn screen(port: u16, sandbox: &Sandbox) -> Screen {
    Screen::new(MessageSocket::new(port)).with_selection_file(sandbox.selection())
}

fn list() -> OptionList {
    OptionList::new(["Count", "Read", "Pick"]).unwrap()
}

#[test]
fn picking_an_item_returns_its_position() {
    let sandbox = Sandbox::new();
    let (port, listener) = common::bind_free_port();
    let pyui = pyui(listener, sandbox.selection(), Some("1"));
    let choice = screen(port, &sandbox).option_list(&list(), None).unwrap();
    assert_eq!(choice, Choice::Picked(1));
    let shown = pyui.join().unwrap();
    assert_eq!(shown.json, r#"{"Count":"0","Read":"1","Pick":"2"}"#);
}

#[test]
fn exit_means_backed_out() {
    let sandbox = Sandbox::new();
    let (port, listener) = common::bind_free_port();
    let pyui = pyui(listener, sandbox.selection(), Some("EXIT"));
    let choice = screen(port, &sandbox).option_list(&list(), None).unwrap();
    assert_eq!(choice, Choice::BackedOut);
    pyui.join().unwrap();
}

#[test]
fn a_stale_selection_is_removed_before_sending() {
    let sandbox = Sandbox::new();
    fs::write(sandbox.selection(), "0").unwrap();
    let (port, listener) = common::bind_free_port();
    let pyui = pyui(listener, sandbox.selection(), Some("2"));
    let choice = screen(port, &sandbox).option_list(&list(), None).unwrap();
    assert_eq!(choice, Choice::Picked(2));
    assert!(pyui.join().unwrap().stale_selection_was_gone);
}

#[test]
fn the_folder_holds_images_and_is_removed_afterwards() {
    let sandbox = Sandbox::new();
    let png = sandbox.root.join("count.png");
    let qoi = sandbox.root.join("read.QOI");
    fs::write(&png, b"png bytes").unwrap();
    fs::write(&qoi, b"qoi bytes").unwrap();
    let list = OptionList::new([
        OptionItem::new("Count").with_image(&png),
        OptionItem::new("Read")
            .with_image(&qoi)
            .with_description("Long"),
        OptionItem::new("Pick"),
    ])
    .unwrap();
    let (port, listener) = common::bind_free_port();
    let pyui = pyui(listener, sandbox.selection(), Some("0"));
    screen(port, &sandbox).option_list(&list, None).unwrap();
    let shown = pyui.join().unwrap();
    assert_eq!(shown.images, ["Count.png", "Read.qoi"]);
    assert!(shown.json.contains(r#""descriptions":{"Read":"Long"}"#));
    assert!(!shown.json_path.parent().unwrap().exists());
}

#[test]
fn the_folder_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = Sandbox::new();
    let (port, listener) = common::bind_free_port();
    let selection = sandbox.selection();
    let pyui = thread::spawn(move || {
        let line = String::from_utf8(common::received_bytes(&listener)).unwrap();
        let start = line.find("[\"").unwrap() + 2;
        let end = line.rfind("\"]").unwrap();
        let folder = Path::new(&line[start..end]).parent().unwrap().to_path_buf();
        let mode = fs::metadata(&folder).unwrap().permissions().mode() & 0o777;
        fs::write(&selection, "0").unwrap();
        mode
    });
    screen(port, &sandbox).option_list(&list(), None).unwrap();
    assert_eq!(pyui.join().unwrap(), 0o700);
}

/// Shows `list()` and lets it time out, leaving it open.
fn timed_out(sandbox: &Sandbox) -> (Screen, Shown, std::os::unix::net::UnixListener) {
    let (port, listener) = common::bind_free_port();
    let pyui = pyui(listener, sandbox.selection(), None);
    let screen = screen(port, sandbox);
    let choice = screen
        .option_list(&list(), Some(Duration::from_millis(300)))
        .unwrap();
    assert_eq!(choice, Choice::TimedOut);
    let mut shown = pyui.join().unwrap();
    let (_, spare) = common::bind_free_port();
    let listener = std::mem::replace(&mut shown.listener, spare);
    listener.set_nonblocking(true).unwrap();
    (screen, shown, listener)
}

#[test]
fn times_out_without_a_selection() {
    let sandbox = Sandbox::new();
    let started = Instant::now();
    let (screen, shown, _listener) = timed_out(&sandbox);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(screen.has_open_list());
    // The list is still on the screen, so its files stay.
    assert!(shown.json_path.exists());
}

#[test]
fn a_second_list_is_refused_while_the_first_is_open() {
    let sandbox = Sandbox::new();
    let (screen, _shown, listener) = timed_out(&sandbox);
    fs::write(sandbox.selection(), "1").unwrap();
    let error = screen.option_list(&list(), None).unwrap_err();
    assert!(matches!(error, WidgetError::ListStillOpen), "{error}");
    assert!(listener.accept().is_err(), "the second list was sent");
    // The first list's answer is still there for wait_for_open_list.
    assert_eq!(fs::read_to_string(sandbox.selection()).unwrap(), "1");
}

#[test]
fn a_clone_sees_the_open_list() {
    let sandbox = Sandbox::new();
    let (screen, _shown, _listener) = timed_out(&sandbox);
    let clone = screen.clone();
    assert!(clone.has_open_list());
    assert!(matches!(
        clone.option_list(&list(), None),
        Err(WidgetError::ListStillOpen)
    ));
}

#[test]
fn wait_for_open_list_returns_its_answer_and_removes_its_files() {
    let sandbox = Sandbox::new();
    let (screen, shown, _listener) = timed_out(&sandbox);
    fs::write(sandbox.selection(), "2").unwrap();
    assert_eq!(screen.wait_for_open_list(None).unwrap(), Choice::Picked(2));
    assert!(!screen.has_open_list());
    assert!(!shown.json_path.parent().unwrap().exists());
}

#[test]
fn wait_for_open_list_can_time_out_again() {
    let sandbox = Sandbox::new();
    let (screen, shown, _listener) = timed_out(&sandbox);
    let choice = screen
        .wait_for_open_list(Some(Duration::from_millis(150)))
        .unwrap();
    assert_eq!(choice, Choice::TimedOut);
    assert!(screen.has_open_list());
    assert!(shown.json_path.exists());
    fs::write(sandbox.selection(), "EXIT").unwrap();
    assert_eq!(screen.wait_for_open_list(None).unwrap(), Choice::BackedOut);
}

#[test]
fn a_new_list_can_follow_once_the_old_one_is_answered() {
    let sandbox = Sandbox::new();
    let (screen, _shown, listener) = timed_out(&sandbox);
    fs::write(sandbox.selection(), "0").unwrap();
    screen.wait_for_open_list(None).unwrap();
    let pyui = pyui(listener, sandbox.selection(), Some("1"));
    assert_eq!(
        screen.option_list(&list(), None).unwrap(),
        Choice::Picked(1)
    );
    pyui.join().unwrap();
}

#[test]
fn wait_for_open_list_without_a_list_is_an_error() {
    let sandbox = Sandbox::new();
    let (port, _listener) = common::bind_free_port();
    let error = screen(port, &sandbox).wait_for_open_list(None).unwrap_err();
    assert!(matches!(error, WidgetError::NoOpenList), "{error}");
}

struct NoButtons;

impl KeySource for NoButtons {
    fn next_press(&mut self, _: Option<Duration>) -> Result<Option<KeyPress>, InputError> {
        Ok(None)
    }
}

#[test]
fn widgets_that_read_buttons_are_refused_while_a_list_is_open() {
    let sandbox = Sandbox::new();
    let (screen, _shown, listener) = timed_out(&sandbox);
    let mut prompt = Prompt::new(
        NoButtons,
        KeySet::parse_list("1 305"),
        KeySet::parse_list("1 304"),
        None,
    )
    .unwrap();
    let paged = PagedText::new("text").show(&screen, &mut prompt);
    assert!(matches!(paged, Err(WidgetError::ListStillOpen)));
    let picker = NumberPicker::new("n", 0..=9)
        .unwrap()
        .show(&screen, &mut prompt);
    assert!(matches!(picker, Err(WidgetError::ListStillOpen)));
    assert!(listener.accept().is_err(), "a widget drew something");
}

#[test]
fn an_unexpected_selection_is_an_error() {
    let sandbox = Sandbox::new();
    let (port, listener) = common::bind_free_port();
    let pyui = pyui(listener, sandbox.selection(), Some("7"));
    let error = screen(port, &sandbox)
        .option_list(&list(), None)
        .unwrap_err();
    assert!(
        matches!(&error, WidgetError::UnexpectedSelection { value } if value == "7"),
        "{error}"
    );
    pyui.join().unwrap();
}

#[test]
fn no_listener_is_a_transport_error() {
    let sandbox = Sandbox::new();
    let (port, listener) = common::bind_free_port();
    drop(listener);
    let error = screen(port, &sandbox)
        .option_list(&list(), None)
        .unwrap_err();
    assert!(matches!(error, WidgetError::Transport(_)), "{error}");
}
