use super::{KeyCode, KeyPress};

const RELEASED: i32 = 0;
const PRESSED: i32 = 1;

/// Follows the Start key so that one press and release ends only one wait.
///
/// Some devices report Start only on release, others on press and release.
/// A release counts only when the press before it was not seen.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StartKey {
    code: KeyCode,
    held: bool,
}

impl StartKey {
    pub(crate) fn new(code: KeyCode) -> Self {
        Self { code, held: false }
    }

    /// Records `press` and returns whether it dismisses a message.
    pub(crate) fn dismisses(&mut self, press: KeyPress) -> bool {
        if press.code != self.code {
            return false;
        }
        match press.value {
            PRESSED => {
                self.held = true;
                true
            }
            RELEASED => !std::mem::replace(&mut self.held, false),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: u16 = 315;

    fn event(code: u16, value: i32) -> KeyPress {
        KeyPress {
            code: KeyCode::new(code),
            value,
        }
    }

    #[test]
    fn a_lone_release_dismisses() {
        let mut start = StartKey::new(KeyCode::new(START));
        assert!(start.dismisses(event(START, 0)));
        assert!(start.dismisses(event(START, 0)));
    }

    #[test]
    fn the_release_of_a_seen_press_does_not() {
        let mut start = StartKey::new(KeyCode::new(START));
        assert!(start.dismisses(event(START, 1)));
        assert!(!start.dismisses(event(START, 2)));
        assert!(!start.dismisses(event(START, 0)));
        assert!(start.dismisses(event(START, 1)));
    }

    #[test]
    fn other_keys_are_ignored() {
        let mut start = StartKey::new(KeyCode::new(START));
        assert!(!start.dismisses(event(305, 1)));
        assert!(start.dismisses(event(START, 0)));
    }
}
