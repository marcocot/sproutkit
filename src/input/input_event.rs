use super::{KeyCode, KeyPress};

const EV_KEY: u16 = 1;

/// One event read from the input device: a key, or an axis such as the d-pad
/// of devices that report it as a hat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputEvent {
    kind: u16,
    code: u16,
    value: i32,
}

impl InputEvent {
    /// Builds an event from its evdev type (1 for a key, 3 for an axis), code
    /// and value.
    #[must_use]
    pub const fn new(kind: u16, code: u16, value: i32) -> Self {
        Self { kind, code, value }
    }

    /// The evdev event type: 1 for a key, 3 for an axis.
    #[must_use]
    pub const fn kind(self) -> u16 {
        self.kind
    }

    /// The evdev code, such as 305 for the south face button or 16 for the
    /// horizontal hat axis.
    #[must_use]
    pub const fn code(self) -> u16 {
        self.code
    }

    /// The evdev value. For a key, 1 is a press, 0 a release and 2 a repeat.
    #[must_use]
    pub const fn value(self) -> i32 {
        self.value
    }

    /// The key event this is, or `None` for an axis.
    #[must_use]
    pub const fn key_press(self) -> Option<KeyPress> {
        if self.kind == EV_KEY {
            Some(KeyPress {
                code: KeyCode::new(self.code),
                value: self.value,
            })
        } else {
            None
        }
    }
}

impl From<KeyPress> for InputEvent {
    fn from(press: KeyPress) -> Self {
        Self::new(EV_KEY, press.code.code(), press.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_event_is_a_key_press() {
        let press = KeyPress {
            code: KeyCode::new(305),
            value: 1,
        };
        let event = InputEvent::from(press);
        assert_eq!(event, InputEvent::new(1, 305, 1));
        assert_eq!(event.key_press(), Some(press));
    }

    #[test]
    fn an_axis_event_is_not() {
        let event = InputEvent::new(3, 16, -1);
        assert_eq!(event.key_press(), None);
        assert_eq!((event.kind(), event.code(), event.value()), (3, 16, -1));
    }
}
