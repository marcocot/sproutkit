use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use super::input_event_record::{RECORD_SIZE, decode};
use super::{InputError, KeyPress, KeySource};

/// A Linux evdev device read on a background thread.
#[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
#[derive(Debug)]
pub struct EventDevice {
    presses: Receiver<KeyPress>,
}

impl EventDevice {
    /// Opens the device at `path` and starts reading key events.
    ///
    /// The reader thread and the open device stay until the next key event
    /// after this value is dropped, so open one device and keep it.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::Open`] when the device cannot be opened or its
    /// reader thread cannot be started.
    pub fn open(path: &Path) -> Result<Self, InputError> {
        let mut file = File::open(path).map_err(|source| InputError::Open {
            path: path.to_path_buf(),
            source,
        })?;
        let (sender, presses) = mpsc::channel();
        // Detached: a blocking read on an input device cannot be interrupted,
        // so the thread ends with the process or when the device goes away.
        thread::Builder::new()
            .name("sproutkit-input".into())
            .spawn(move || {
                let mut record = [0_u8; RECORD_SIZE];
                while file.read_exact(&mut record).is_ok() {
                    if let Some(press) = decode(&record) {
                        if sender.send(press).is_err() {
                            break;
                        }
                    }
                }
            })
            .map_err(|source| InputError::Open {
                path: path.to_path_buf(),
                source,
            })?;
        Ok(Self { presses })
    }
}

impl KeySource for EventDevice {
    fn next_press(&mut self, timeout: Option<Duration>) -> Result<Option<KeyPress>, InputError> {
        match timeout {
            None => self
                .presses
                .recv()
                .map(Some)
                .map_err(|_| InputError::Disconnected),
            Some(limit) => match self.presses.recv_timeout(limit) {
                Ok(press) => Ok(Some(press)),
                Err(RecvTimeoutError::Timeout) => Ok(None),
                Err(RecvTimeoutError::Disconnected) => Err(InputError::Disconnected),
            },
        }
    }
}
