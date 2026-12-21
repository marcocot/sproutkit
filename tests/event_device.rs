//! Feeds `EventDevice` through a named pipe, so the queue it keeps can be tested without uinput.
#![cfg(target_os = "linux")]

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, sleep};
use std::time::Duration;

use sproutkit::{Confirmation, EventDevice, KeyCode, KeyPress, KeySet, KeySource, Prompt};

const RECORD_SIZE: usize = 2 * size_of::<usize>() + 8;
const SOUTH: u16 = 305;
const EAST: u16 = 304;

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Pipe {
    path: PathBuf,
    writer: File,
}

impl Pipe {
    fn open() -> (Self, EventDevice) {
        let path = std::env::temp_dir().join(format!(
            "sproutkit-event-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let status = Command::new("mkfifo").arg(&path).status().unwrap();
        assert!(status.success(), "mkfifo failed");
        // Opening one end of a pipe blocks until the other end is open too.
        let writer = {
            let path = path.clone();
            thread::spawn(move || OpenOptions::new().write(true).open(path).unwrap())
        };
        let device = EventDevice::open(&path).unwrap();
        let writer = writer.join().unwrap();
        (Self { path, writer }, device)
    }

    fn key(&mut self, code: u16, value: i32) {
        let mut record = vec![0_u8; RECORD_SIZE - 8];
        record.extend_from_slice(&1_u16.to_ne_bytes());
        record.extend_from_slice(&code.to_ne_bytes());
        record.extend_from_slice(&value.to_ne_bytes());
        self.writer.write_all(&record).unwrap();
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[test]
fn zero_timeout_on_an_empty_queue_is_none() {
    let (mut pipe, mut device) = Pipe::open();
    assert_eq!(device.next_press(Some(Duration::ZERO)).unwrap(), None);
    pipe.key(SOUTH, 1);
    assert_eq!(
        device.next_press(Some(Duration::from_secs(5))).unwrap(),
        Some(KeyPress {
            code: KeyCode::new(SOUTH),
            value: 1
        })
    );
}

#[test]
fn press_made_before_confirm_does_not_answer_it() {
    let (mut pipe, device) = Pipe::open();
    let mut prompt = Prompt::new(
        device,
        KeySet::parse_list("1 305"),
        KeySet::parse_list("1 304"),
        None,
    )
    .unwrap();
    pipe.key(SOUTH, 1);
    pipe.key(SOUTH, 0);
    // Give the reader thread time to queue both events before the prompt asks.
    sleep(Duration::from_millis(200));
    let answer = thread::spawn(move || prompt.confirm(Some(Duration::from_secs(5))));
    sleep(Duration::from_millis(200));
    pipe.key(EAST, 1);
    assert_eq!(answer.join().unwrap().unwrap(), Confirmation::Cancelled);
}
