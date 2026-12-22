use std::fmt;
use std::time::{Duration, Instant};

use super::start_key::StartKey;
use super::{ButtonSet, Confirmation, InputError, InputEvent, KeyCode, KeyRole, KeySet, KeySource};

const PRESSED: i32 = 1;

/// Waits for the player to answer a question with the device's buttons.
///
/// Each call to [`Prompt::confirm`], [`Prompt::acknowledge`] or
/// [`Prompt::next_button`] first drops the key events already waiting, the way spruce's own `confirm` starts a fresh
/// `getevent`. Only a press made after the call starts answers it, so a press
/// made while the app was busy cannot answer the next question.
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
pub struct Prompt<S> {
    source: S,
    confirm: KeySet,
    cancel: KeySet,
    up: ButtonSet,
    down: ButtonSet,
    left: ButtonSet,
    right: ButtonSet,
    start: Option<StartKey>,
}

impl<S> fmt::Debug for Prompt<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Prompt")
            .field("confirm", &self.confirm)
            .field("cancel", &self.cancel)
            .field("up", &self.up)
            .field("down", &self.down)
            .field("left", &self.left)
            .field("right", &self.right)
            .field("start", &self.start)
            .finish_non_exhaustive()
    }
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
            up: ButtonSet::default(),
            down: ButtonSet::default(),
            left: ButtonSet::default(),
            right: ButtonSet::default(),
            start: start.map(StartKey::new),
        })
    }

    /// Adds the d-pad, which [`Prompt::next_button`] reports.
    ///
    /// A prompt made by [`Prompt::new`] has no d-pad. An empty set leaves its
    /// direction without a button, which [`Prompt::has_keys`] tells.
    #[must_use]
    pub fn with_directions(
        mut self,
        up: ButtonSet,
        down: ButtonSet,
        left: ButtonSet,
        right: ButtonSet,
    ) -> Self {
        self.up = up;
        self.down = down;
        self.left = left;
        self.right = right;
        self
    }

    /// Returns whether at least one button plays `role`. Always true for
    /// [`KeyRole::Confirm`] and [`KeyRole::Cancel`].
    #[must_use]
    pub fn has_keys(&self, role: KeyRole) -> bool {
        match role {
            KeyRole::Confirm => !self.confirm.is_empty(),
            KeyRole::Cancel => !self.cancel.is_empty(),
            KeyRole::Up => !self.up.is_empty(),
            KeyRole::Down => !self.down.is_empty(),
            KeyRole::Left => !self.left.is_empty(),
            KeyRole::Right => !self.right.is_empty(),
        }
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
        let answer = self.wait_for(timeout, |prompt, event| {
            let press = event.key_press().filter(|press| press.value == PRESSED)?;
            if prompt.confirm.contains(press.code) {
                Some(Confirmation::Confirmed)
            } else if prompt.cancel.contains(press.code) {
                Some(Confirmation::Cancelled)
            } else {
                None
            }
        })?;
        Ok(answer.unwrap_or(Confirmation::TimedOut))
    }

    /// Waits for a button with a role and returns that role, or `None` when
    /// `timeout` runs out first.
    ///
    /// The roles are confirm, cancel and the four directions of the d-pad
    /// added with [`Prompt::with_directions`]. Only presses count, as in
    /// [`Prompt::confirm`]; a d-pad that reports a hat counts when the hat
    /// reaches a direction, not when it springs back. The Start key is not
    /// reported. A button with several roles reports the first of confirm,
    /// cancel, up, down, left, right.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::Disconnected`] when the source stops delivering.
    pub fn next_button(
        &mut self,
        timeout: Option<Duration>,
    ) -> Result<Option<KeyRole>, InputError> {
        self.wait_for(timeout, Self::role_pressed_by)
    }

    /// Waits until the player dismisses a message.
    ///
    /// A press of a confirm or cancel key ends the wait. So does the Start
    /// key, on press or on release, because spruce reports Start only on
    /// release on the TSP-S. One press and release of Start ends one wait: the
    /// release of a press already seen is skipped. Repeats never count.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::Disconnected`] when the source stops delivering.
    pub fn acknowledge(&mut self) -> Result<(), InputError> {
        self.drop_waiting_events()?;
        loop {
            let Some((event, start_dismisses)) = self.read(None)? else {
                continue;
            };
            let dismissed = start_dismisses
                || event.key_press().is_some_and(|press| {
                    press.value == PRESSED
                        && (self.confirm.contains(press.code) || self.cancel.contains(press.code))
                });
            if dismissed {
                return Ok(());
            }
        }
    }

    // Drops what is waiting, then reads until `accept` returns a value or the
    // deadline passes, which gives `Ok(None)`.
    fn wait_for<T>(
        &mut self,
        timeout: Option<Duration>,
        accept: impl Fn(&Self, InputEvent) -> Option<T>,
    ) -> Result<Option<T>, InputError> {
        let deadline = timeout.map(|limit| Instant::now() + limit);
        self.drop_waiting_events()?;
        loop {
            let remaining = deadline.map(|end| end.saturating_duration_since(Instant::now()));
            if remaining == Some(Duration::ZERO) {
                return Ok(None);
            }
            match self.read(remaining)? {
                // Only a deadline ends the wait; without one, an empty read is a spurious wake-up.
                None if deadline.is_none() => {}
                None => return Ok(None),
                Some((event, _)) => {
                    if let Some(value) = accept(self, event) {
                        return Ok(Some(value));
                    }
                }
            }
        }
    }

    fn role_pressed_by(&self, event: InputEvent) -> Option<KeyRole> {
        if let Some(press) = event.key_press().filter(|press| press.value == PRESSED) {
            if self.confirm.contains(press.code) {
                return Some(KeyRole::Confirm);
            }
            if self.cancel.contains(press.code) {
                return Some(KeyRole::Cancel);
            }
        }
        [
            (KeyRole::Up, &self.up),
            (KeyRole::Down, &self.down),
            (KeyRole::Left, &self.left),
            (KeyRole::Right, &self.right),
        ]
        .into_iter()
        .find_map(|(role, buttons)| buttons.is_pressed_by(event).then_some(role))
    }

    // Every event goes through here so the Start key's state stays right.
    fn read(
        &mut self,
        timeout: Option<Duration>,
    ) -> Result<Option<(InputEvent, bool)>, InputError> {
        Ok(self.source.next_event(timeout)?.map(|event| {
            let start_dismisses = match (event.key_press(), self.start.as_mut()) {
                (Some(press), Some(start)) => start.dismisses(press),
                _ => false,
            };
            (event, start_dismisses)
        }))
    }

    fn drop_waiting_events(&mut self) -> Result<(), InputError> {
        while self.read(Some(Duration::ZERO))?.is_some() {}
        Ok(())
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

    /// `queued` holds events already waiting when a call starts; `later` holds
    /// events that arrive while it waits, so a zero timeout never sees them.
    struct FakeSource {
        queued: VecDeque<KeyPress>,
        later: VecDeque<Result<Option<KeyPress>, InputError>>,
    }

    impl KeySource for FakeSource {
        fn next_press(
            &mut self,
            timeout: Option<Duration>,
        ) -> Result<Option<KeyPress>, InputError> {
            if let Some(press) = self.queued.pop_front() {
                return Ok(Some(press));
            }
            if timeout == Some(Duration::ZERO) {
                return Ok(None);
            }
            self.later
                .pop_front()
                .unwrap_or(Err(InputError::Disconnected))
        }
    }

    struct EndlessUnrelatedKeys;

    impl KeySource for EndlessUnrelatedKeys {
        fn next_press(
            &mut self,
            timeout: Option<Duration>,
        ) -> Result<Option<KeyPress>, InputError> {
            if timeout == Some(Duration::ZERO) {
                return Ok(None);
            }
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

    fn source(later: Vec<Result<Option<KeyPress>, InputError>>) -> FakeSource {
        FakeSource {
            queued: VecDeque::new(),
            later: later.into(),
        }
    }

    fn prompt(later: Vec<Result<Option<KeyPress>, InputError>>) -> Prompt<FakeSource> {
        queued_prompt(Vec::new(), later)
    }

    fn queued_prompt(
        queued: Vec<KeyPress>,
        later: Vec<Result<Option<KeyPress>, InputError>>,
    ) -> Prompt<FakeSource> {
        let mut source = source(later);
        source.queued = queued.into();
        Prompt::new(source, keys(A), keys(B), Some(KeyCode::new(START))).unwrap()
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
    fn confirm_without_timeout_keeps_waiting_after_an_empty_read() {
        let mut prompt = prompt(vec![Ok(None), Ok(Some(press(B, 1)))]);
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Cancelled);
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
        assert!(prompt.source.later.is_empty());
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
        assert!(prompt.source.later.is_empty());
    }

    #[test]
    fn same_key_in_both_sets_confirms() {
        let mut prompt =
            Prompt::new(source(vec![Ok(Some(press(A, 1)))]), keys(A), keys(A), None).unwrap();
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Confirmed);
    }

    #[test]
    fn repeat_does_not_confirm() {
        let mut prompt = prompt(vec![Ok(Some(press(A, 2))), Ok(Some(press(B, 1)))]);
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Cancelled);
    }

    #[test]
    fn empty_confirm_set_is_rejected() {
        let result = Prompt::new(source(Vec::new()), KeySet::default(), keys(B), None);
        assert!(matches!(
            result,
            Err(InputError::NoUsableKeys {
                role: KeyRole::Confirm
            })
        ));
    }

    #[test]
    fn empty_cancel_set_is_rejected() {
        let result = Prompt::new(source(Vec::new()), keys(A), KeySet::default(), None);
        assert!(matches!(
            result,
            Err(InputError::NoUsableKeys {
                role: KeyRole::Cancel
            })
        ));
    }

    #[test]
    fn debug_leaves_out_the_source() {
        struct NotDebug;
        let prompt = Prompt {
            source: NotDebug,
            confirm: keys(A),
            cancel: keys(B),
            up: ButtonSet::default(),
            down: ButtonSet::default(),
            left: ButtonSet::default(),
            right: ButtonSet::default(),
            start: None,
        };
        let shown = format!("{prompt:?}");
        assert!(shown.starts_with("Prompt { confirm: KeySet("), "{shown}");
        assert!(shown.ends_with(", start: None, .. }"), "{shown}");
    }

    #[test]
    fn press_queued_before_confirm_is_ignored() {
        let mut prompt = queued_prompt(vec![press(A, 1)], vec![Ok(Some(press(B, 1)))]);
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Cancelled);
    }

    #[test]
    fn press_queued_before_acknowledge_is_ignored() {
        let mut prompt = queued_prompt(
            vec![press(A, 1), press(A, 0)],
            vec![Ok(Some(press(B, 1))), Ok(Some(press(A, 1)))],
        );
        prompt.acknowledge().unwrap();
        assert_eq!(prompt.source.later.len(), 1);
    }

    #[test]
    fn start_press_acknowledges() {
        let mut prompt = prompt(vec![Ok(Some(press(START, 1)))]);
        prompt.acknowledge().unwrap();
    }

    #[test]
    fn start_press_and_release_dismiss_one_acknowledge_only() {
        // The release reaches the queue after the second call drained it.
        let mut prompt = prompt(vec![
            Ok(Some(press(START, 1))),
            Ok(Some(press(START, 0))),
            Ok(Some(press(B, 1))),
        ]);
        prompt.acknowledge().unwrap();
        assert_eq!(prompt.source.later.len(), 2);
        prompt.acknowledge().unwrap();
        assert!(prompt.source.later.is_empty());
    }

    #[test]
    fn start_release_already_queued_is_dropped() {
        let mut prompt = prompt(vec![Ok(Some(press(START, 1))), Ok(Some(press(B, 1)))]);
        prompt.acknowledge().unwrap();
        prompt.source.queued.push_back(press(START, 0));
        prompt.acknowledge().unwrap();
        assert!(prompt.source.later.is_empty());
    }

    #[test]
    fn start_held_before_acknowledge_does_not_dismiss_on_release() {
        let mut prompt = queued_prompt(
            vec![press(START, 1)],
            vec![Ok(Some(press(START, 0))), Ok(Some(press(B, 1)))],
        );
        prompt.acknowledge().unwrap();
        assert!(prompt.source.later.is_empty());
    }

    const HAT_X: u16 = 16;
    const HAT_Y: u16 = 17;

    struct FakeEvents(VecDeque<InputEvent>);

    impl KeySource for FakeEvents {
        fn next_press(&mut self, _: Option<Duration>) -> Result<Option<KeyPress>, InputError> {
            unreachable!("Prompt reads through next_event")
        }

        fn next_event(
            &mut self,
            timeout: Option<Duration>,
        ) -> Result<Option<InputEvent>, InputError> {
            if timeout == Some(Duration::ZERO) {
                return Ok(None);
            }
            self.0.pop_front().map(Some).ok_or(InputError::Disconnected)
        }
    }

    fn pad(events: Vec<InputEvent>) -> Prompt<FakeEvents> {
        Prompt::new(
            FakeEvents(events.into()),
            keys(A),
            keys(B),
            Some(KeyCode::new(START)),
        )
        .unwrap()
        .with_directions(
            ButtonSet::parse_list("3 17 -1"),
            ButtonSet::parse_list("3 17 1"),
            ButtonSet::parse_list("3 16 -1"),
            ButtonSet::parse_list("3 16 1;1 307"),
        )
    }

    fn axis(code: u16, value: i32) -> InputEvent {
        InputEvent::new(3, code, value)
    }

    fn key(code: u16, value: i32) -> InputEvent {
        InputEvent::new(1, code, value)
    }

    #[test]
    fn next_button_reports_each_role() {
        let cases = [
            (key(A, 1), KeyRole::Confirm),
            (key(B, 1), KeyRole::Cancel),
            (axis(HAT_Y, -1), KeyRole::Up),
            (axis(HAT_Y, 1), KeyRole::Down),
            (axis(HAT_X, -1), KeyRole::Left),
            (axis(HAT_X, 1), KeyRole::Right),
            (key(307, 1), KeyRole::Right),
        ];
        for (event, role) in cases {
            assert_eq!(pad(vec![event]).next_button(None).unwrap(), Some(role));
        }
    }

    #[test]
    fn next_button_skips_releases_centring_and_other_keys() {
        let mut prompt = pad(vec![
            key(A, 0),
            key(A, 2),
            axis(HAT_X, 0),
            key(START, 1),
            key(999, 1),
            axis(HAT_X, 1),
        ]);
        assert_eq!(prompt.next_button(None).unwrap(), Some(KeyRole::Right));
    }

    #[test]
    fn next_button_times_out() {
        let mut prompt = Prompt::new(EndlessUnrelatedKeys, keys(A), keys(B), None).unwrap();
        let started = Instant::now();
        assert_eq!(
            prompt.next_button(Some(Duration::from_millis(50))).unwrap(),
            None
        );
        assert!(started.elapsed() < Duration::from_millis(200));
    }

    #[test]
    fn next_button_drops_presses_made_before_it_asked() {
        let mut prompt = queued_prompt(vec![press(A, 1)], vec![Ok(Some(press(B, 1)))]);
        assert_eq!(prompt.next_button(None).unwrap(), Some(KeyRole::Cancel));
    }

    #[test]
    fn next_button_without_directions_ignores_the_hat() {
        let mut prompt = Prompt::new(
            FakeEvents(vec![axis(HAT_X, 1), key(B, 1)].into()),
            keys(A),
            keys(B),
            None,
        )
        .unwrap();
        assert_eq!(prompt.next_button(None).unwrap(), Some(KeyRole::Cancel));
    }

    #[test]
    fn confirm_ignores_axis_events() {
        let mut prompt = pad(vec![axis(HAT_X, 1), key(A, 1)]);
        assert_eq!(prompt.confirm(None).unwrap(), Confirmation::Confirmed);
    }

    #[test]
    fn has_keys_follows_the_sets() {
        let plain = prompt(Vec::new());
        assert!(plain.has_keys(KeyRole::Confirm));
        assert!(plain.has_keys(KeyRole::Cancel));
        assert!(!plain.has_keys(KeyRole::Up));
        let full = pad(Vec::new());
        for role in [KeyRole::Up, KeyRole::Down, KeyRole::Left, KeyRole::Right] {
            assert!(full.has_keys(role), "{role}");
        }
    }

    #[test]
    fn start_auto_repeat_is_ignored() {
        let mut prompt = prompt(vec![
            Ok(Some(press(START, 2))),
            Ok(Some(press(START, 2))),
            Ok(Some(press(B, 1))),
        ]);
        prompt.acknowledge().unwrap();
        assert!(prompt.source.later.is_empty());
    }
}
