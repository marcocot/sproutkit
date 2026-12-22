use super::InputEvent;

const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const PRESSED: i32 = 1;

/// One button from a spruce `.cfg` key list, which may be an axis position.
///
/// spruce writes a key as `"1 305"`, a key with the value of its press as
/// `"1 105 1"`, and a direction of a d-pad that reports a hat axis as
/// `"3 16 -1"` (type, code, value). A [`KeySet`](crate::KeySet) only takes
/// the first form; d-pads need the other two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Button {
    kind: u16,
    code: u16,
    value: i32,
}

impl Button {
    /// Parses one entry of a spruce `.cfg` key list.
    ///
    /// Accepts `"1 <code>"`, `"1 <code> <value>"` and `"3 <code> <value>"`.
    /// Other event types, axes without a value and named keys are rejected.
    #[must_use]
    pub fn parse_spruce(spec: &str) -> Option<Self> {
        let fields: Vec<&str> = spec.split_whitespace().collect();
        let (kind, code, value) = match fields.as_slice() {
            [kind, code] => (kind.parse().ok()?, code.parse().ok()?, None),
            [kind, code, value] => (
                kind.parse().ok()?,
                code.parse().ok()?,
                Some(value.parse().ok()?),
            ),
            _ => return None,
        };
        match (kind, value) {
            (EV_KEY, value) => Some(Self {
                kind,
                code,
                value: value.unwrap_or(PRESSED),
            }),
            (EV_ABS, Some(value)) => Some(Self { kind, code, value }),
            _ => None,
        }
    }

    /// Returns whether `event` is a press of this button: a key going down,
    /// or the axis reaching this button's position. Releases and repeats are
    /// not presses.
    #[must_use]
    pub fn is_pressed_by(&self, event: InputEvent) -> bool {
        event.kind() == self.kind && event.code() == self.code && event.value() == self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pressed(spec: &str, kind: u16, code: u16, value: i32) -> bool {
        Button::parse_spruce(spec)
            .unwrap()
            .is_pressed_by(InputEvent::new(kind, code, value))
    }

    #[test]
    fn a_plain_key_is_pressed_by_its_press_only() {
        assert!(pressed("1 305", 1, 305, 1));
        assert!(!pressed("1 305", 1, 305, 0));
        assert!(!pressed("1 305", 1, 305, 2));
        assert!(!pressed("1 305", 1, 304, 1));
    }

    #[test]
    fn a_key_with_a_value_uses_it() {
        assert!(pressed("1 105 1", 1, 105, 1));
        assert!(!pressed("1 105 1", 1, 105, 0));
    }

    #[test]
    fn a_hat_direction_is_pressed_by_its_position() {
        assert!(pressed("3 16 -1", 3, 16, -1));
        assert!(!pressed("3 16 -1", 3, 16, 0));
        assert!(!pressed("3 16 -1", 3, 16, 1));
        assert!(!pressed("3 16 -1", 1, 16, -1));
    }

    #[test]
    fn trims_whitespace() {
        assert!(pressed("  3   17 1 \r", 3, 17, 1));
    }

    #[test]
    fn rejects_what_it_cannot_match() {
        for spec in [
            "3 16",
            "2 0 1",
            "B_UP",
            "",
            "1",
            "1 305 1 2",
            "1 -1",
            "3 16 x",
        ] {
            assert_eq!(Button::parse_spruce(spec), None, "{spec:?}");
        }
    }
}
