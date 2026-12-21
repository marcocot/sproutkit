use std::time::{Duration, Instant};

use super::{Confirmation, InputError, KeyCode, KeyRole, KeySet, KeySource};

const PRESSED: i32 = 1;

/// Waits for the player to answer a question with the device's buttons.
///
/// A press that arrives between opening the device and calling
/// [`Prompt::confirm`] is still queued and counts, so open the device right
/// before asking.
///
/// ```no_run
/// # #[cfg(target_os = "linux")]
/// # fn main() -> Result<(), sproutkit::InputError> {
/// use std::path::Path;
/// use std::time::Duration;
/// use sproutkit::{Confirmation, EventDevice, KeySet, Prompt};
///
/// let device = EventDevice::open(Path::new("/dev/input/event3"))?;
/// let confirm = KeySet::parse_list("1 305");
/// let cancel = KeySet::parse_list("1 304");
/// let mut prompt = Prompt::new(device, confirm, cancel, None)?;
/// if prompt.confirm(Some(Duration::from_secs(30)))? == Confirmation::Confirmed {
///     // go ahead
/// }
/// # Ok(())
/// # }
/// # #[cfg(not(target_os = "linux"))]
/// # fn main() {}
/// ```
pub struct Prompt<S: KeySource> {
    source: S,
    confirm: KeySet,
    cancel: KeySet,
    start: Option<KeyCode>,
}

impl<S: KeySource> Prompt<S> {
    /// Creates a prompt that reads keys from `source`.
    ///
    /// `start` is the Start key, which [`Prompt::acknowledge`] also accepts.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::NoUsableKeys`] when `confirm` or `cancel` is empty.
    pub fn new(
        source: S,
        confirm: KeySet,
        cancel: KeySet,
        start: Option<KeyCode>,
    ) -> Result<Self, InputError> {
        if confirm.is_empty() {
            return Err(InputError::NoUsableKeys {
                role: KeyRole::Confirm,
            });
        }
        if cancel.is_empty() {
            return Err(InputError::NoUsableKeys {
                role: KeyRole::Cancel,
            });
        }
        Ok(Self {
            source,
            confirm,
            cancel,
            start,
        })
    }

    /// Waits for a confirm or cancel key to be pressed.
    ///
    /// Only presses count, not releases or repeats. `timeout` covers the whole
    /// wait, however many unrelated keys arrive; `None` waits forever. A key in
    /// both sets confirms.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::Disconnected`] when the source stops delivering.
    pub fn confirm(&mut self, timeout: Option<Duration>) -> Result<Confirmation, InputError> {
        let deadline = timeout.map(|limit| Instant::now() + limit);
        loop {
            let remaining = deadline.map(|end| end.saturating_duration_since(Instant::now()));
            if remaining == Some(Duration::ZERO) {
                return Ok(Confirmation::TimedOut);
            }
            match self.source.next_press(remaining)? {
                None => return Ok(Confirmation::TimedOut),
                Some(press) if press.value == PRESSED => {
                    if self.confirm.contains(press.code) {
                        return Ok(Confirmation::Confirmed);
                    }
                    if self.cancel.contains(press.code) {
                        return Ok(Confirmation::Cancelled);
                    }
                }
                Some(_) => {}
            }
        }
    }

    /// Waits until the player dismisses a message.
    ///
    /// A press of a confirm or cancel key ends the wait. So does any event of
    /// the Start key, because spruce reports Start only on release on the
    /// TSP-S.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::Disconnected`] when the source stops delivering.
    pub fn acknowledge(&mut self) -> Result<(), InputError> {
        loop {
            let Some(press) = self.source.next_press(None)? else {
                continue;
            };
            let dismissed = (press.value == PRESSED
                && (self.confirm.contains(press.code) || self.cancel.contains(press.code)))
                || self.start == Some(press.code);
            if dismissed {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::thread::sleep;
    use std::time::Instant;

    use super::*;
    use crate::KeyPress;

    const A: u16 = 305;
    const B: u16 = 304;
    const START: u16 = 315;

    struct FakeSource(VecDeque<Result<Option<KeyPress>, InputError>>);

    impl KeySource for FakeSource {
        fn next_press(&mut self, _: Option<Duration>) -> Result<Option<KeyPress>, InputError> {
            self.0.pop_front().unwrap_or(Err(InputError::Disconnected))
        }
    }

    struct EndlessUnrelatedKeys;

    impl KeySource for EndlessUnrelatedKeys {
        fn next_press(&mut self, _: Option<Duration>) -> Result<Option<KeyPress>, InputError> {
            sleep(Duration::from_millis(10));
            Ok(Some(press(999, 1)))
        }
    }

    fn press(code: u16, value: i32) -> KeyPress {
        KeyPress {
            code: KeyCode::new(code),
            value,
        }
    }

    fn keys(code: u16) -> KeySet {
        KeySet::parse_list(&format!("1 {code}"))
    }

    fn prompt(events: Vec<Result<Option<KeyPress>, InputError>>) -> Prompt<FakeSource> {
        Prompt::new(
            FakeSource(events.into()),
            keys(A),
            keys(B),
            Some(KeyCode::new(START)),
        )
        .unwrap()
    }

    #[test]
    fn confirm_on_a_press() {
        let mut prompt = prompt(vec![Ok(Some(press(A, 1)))]);
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Confirmed);
    }

    #[test]
    fn cancel_on_b_press() {
        let mut prompt = prompt(vec![Ok(Some(press(B, 1)))]);
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Cancelled);
    }

    #[test]
    fn release_does_not_confirm() {
        let mut prompt = prompt(vec![Ok(Some(press(A, 0))), Ok(Some(press(B, 1)))]);
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Cancelled);
    }

    #[test]
    fn times_out() {
        let mut prompt = prompt(vec![Ok(None)]);
        let outcome = prompt.confirm(Some(Duration::from_secs(1))).unwrap();
        assert_eq!(outcome, Confirmation::TimedOut);
    }

    #[test]
    fn deadline_is_overall() {
        let mut prompt = Prompt::new(EndlessUnrelatedKeys, keys(A), keys(B), None).unwrap();
        let started = Instant::now();
        let outcome = prompt.confirm(Some(Duration::from_millis(50))).unwrap();
        assert_eq!(outcome, Confirmation::TimedOut);
        assert!(started.elapsed() < Duration::from_millis(200));
    }

    #[test]
    fn disconnect_is_error() {
        let mut prompt = prompt(vec![Err(InputError::Disconnected)]);
        assert!(matches!(
            prompt.confirm(None),
            Err(InputError::Disconnected)
        ));
    }

    #[test]
    fn start_release_acknowledges() {
        let mut prompt = prompt(vec![Ok(Some(press(999, 1))), Ok(Some(press(START, 0)))]);
        prompt.acknowledge().unwrap();
        assert!(prompt.source.0.is_empty());
    }

    #[test]
    fn acknowledge_on_a_press() {
        let mut prompt = prompt(vec![Ok(Some(press(A, 1)))]);
        prompt.acknowledge().unwrap();
    }

    #[test]
    fn acknowledge_ignores_a_release_of_a_confirm_key() {
        let mut prompt = prompt(vec![Ok(Some(press(A, 0)))]);
        assert!(matches!(
            prompt.acknowledge(),
            Err(InputError::Disconnected)
        ));
    }

    #[test]
    fn acknowledge_keeps_waiting_after_a_timeout() {
        let mut prompt = prompt(vec![Ok(None), Ok(Some(press(B, 1)))]);
        prompt.acknowledge().unwrap();
        assert!(prompt.source.0.is_empty());
    }

    #[test]
    fn same_key_in_both_sets_confirms() {
        let mut prompt = Prompt::new(
            FakeSource(vec![Ok(Some(press(A, 1)))].into()),
            keys(A),
            keys(A),
            None,
        )
        .unwrap();
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Confirmed);
    }

    #[test]
    fn repeat_does_not_confirm() {
        let mut prompt = prompt(vec![Ok(Some(press(A, 2))), Ok(Some(press(B, 1)))]);
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Cancelled);
    }

    #[test]
    fn empty_confirm_set_is_rejected() {
        let result = Prompt::new(
            FakeSource(VecDeque::new()),
            KeySet::default(),
            keys(B),
            None,
        );
        assert!(matches!(
            result,
            Err(InputError::NoUsableKeys {
                role: KeyRole::Confirm
            })
        ));
    }

    #[test]
    fn empty_cancel_set_is_rejected() {
        let result = Prompt::new(
            FakeSource(VecDeque::new()),
            keys(A),
            KeySet::default(),
            None,
        );
        assert!(matches!(
            result,
            Err(InputError::NoUsableKeys {
                role: KeyRole::Cancel
            })
        ));
    }
}
