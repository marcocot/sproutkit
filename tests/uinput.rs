//! Drives `EventDevice` and `Prompt` with a virtual gamepad made through uinput.
//!
//! Needs write access to `/dev/uinput` and `SPROUTKIT_UINPUT=1`.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::sync::mpsc;
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, EventType, InputEvent, KeyCode as EvdevKey};
use sproutkit::{Confirmation, EventDevice, KeyCode, KeySet, Prompt};

const SOUTH: u16 = 305;
const EAST: u16 = 304;
const START: u16 = 315;

struct VirtualPad {
    device: VirtualDevice,
    node: PathBuf,
}

impl VirtualPad {
    fn new() -> Self {
        let mut keys = AttributeSet::<EvdevKey>::new();
        for code in [EAST, SOUTH, START] {
            keys.insert(EvdevKey::new(code));
        }
        let mut device = VirtualDevice::builder()
            .unwrap()
            .name("sproutkit test pad")
            .with_keys(&keys)
            .unwrap()
            .build()
            .unwrap();
        let node = device
            .enumerate_dev_nodes_blocking()
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        Self { device, node }
    }

    fn open(&self) -> EventDevice {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match EventDevice::open(&self.node) {
                Ok(device) => return device,
                Err(error) => {
                    assert!(
                        Instant::now() < deadline,
                        "cannot open {}: {error} (check permissions on the event node; CI installs a udev rule)",
                        self.node.display()
                    );
                    sleep(Duration::from_millis(50));
                }
            }
        }
    }

    fn press(&mut self, code: u16) {
        self.device
            .emit(&[InputEvent::new(EventType::KEY.0, code, 1)])
            .unwrap();
    }

    fn release(&mut self, code: u16) {
        self.device
            .emit(&[InputEvent::new(EventType::KEY.0, code, 0)])
            .unwrap();
    }
}

fn enabled() -> bool {
    let on = std::env::var("SPROUTKIT_UINPUT").is_ok_and(|value| value == "1");
    if !on {
        println!("skipped: SPROUTKIT_UINPUT is not 1");
    }
    on
}

fn prompt(pad: &VirtualPad, confirm: &str, cancel: &str) -> Prompt<EventDevice> {
    Prompt::new(
        pad.open(),
        KeySet::parse_list(confirm),
        KeySet::parse_list(cancel),
        Some(KeyCode::new(START)),
    )
    .unwrap()
}

/// Runs `work` on its own thread and fails the test instead of hanging when it does not finish.
fn within_deadline<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the blocking call did not return within 5 seconds")
}

#[test]
#[ignore = "needs /dev/uinput"]
fn a_confirms() {
    if !enabled() {
        return;
    }
    let mut pad = VirtualPad::new();
    let mut prompt = prompt(&pad, "1 305", "1 304");
    pad.press(SOUTH);
    assert_eq!(
        prompt.confirm(Some(Duration::from_secs(5))).unwrap(),
        Confirmation::Confirmed
    );
}

#[test]
#[ignore = "needs /dev/uinput"]
fn swapped_buttons() {
    if !enabled() {
        return;
    }
    let mut pad = VirtualPad::new();
    let mut prompt = prompt(&pad, "1 304", "1 305");
    pad.press(EAST);
    assert_eq!(
        prompt.confirm(Some(Duration::from_secs(5))).unwrap(),
        Confirmation::Confirmed
    );
}

#[test]
#[ignore = "needs /dev/uinput"]
fn times_out_without_input() {
    if !enabled() {
        return;
    }
    let pad = VirtualPad::new();
    let mut prompt = prompt(&pad, "1 305", "1 304");
    assert_eq!(
        prompt.confirm(Some(Duration::from_millis(100))).unwrap(),
        Confirmation::TimedOut
    );
}

#[test]
#[ignore = "needs /dev/uinput"]
fn start_release_acknowledges() {
    if !enabled() {
        return;
    }
    let mut pad = VirtualPad::new();
    // The kernel drops a release for a key that is not down, so Start goes down before the device opens.
    pad.press(START);
    let mut prompt = prompt(&pad, "1 305", "1 304");
    // spruce reports Start only on release on the TSP-S, so the release alone must do it.
    pad.release(START);
    within_deadline(move || prompt.acknowledge().unwrap());
}

#[test]
#[ignore = "needs /dev/uinput"]
fn release_of_a_does_not_confirm() {
    if !enabled() {
        return;
    }
    let mut pad = VirtualPad::new();
    // The kernel drops a release for a key that is not down, so A goes down before the device opens.
    pad.press(SOUTH);
    let mut prompt = prompt(&pad, "1 305", "1 304");
    // The press that launched the app can end with a release after the prompt opens.
    pad.release(SOUTH);
    pad.press(EAST);
    assert_eq!(
        prompt.confirm(Some(Duration::from_secs(5))).unwrap(),
        Confirmation::Cancelled
    );
}
