const EV_KEY: u16 = 1;

/// A Linux evdev key code, such as 305 for the south face button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyCode(u16);

impl KeyCode {
    /// Wraps a raw evdev key code.
    #[must_use]
    pub const fn new(code: u16) -> Self {
        Self(code)
    }

    /// Returns the raw evdev key code.
    #[must_use]
    pub const fn code(self) -> u16 {
        self.0
    }

    /// Parses one entry of a spruce `.cfg` key list, such as `"1 305"`.
    ///
    /// Only `EV_KEY` entries (two integers, the first being `1`) are accepted;
    /// analog entries like `"3 2 255"` and named keys are rejected.
    #[must_use]
    pub fn parse_spruce(spec: &str) -> Option<Self> {
        let mut fields = spec.split_whitespace();
        let event_type: u16 = fields.next()?.parse().ok()?;
        let code: u16 = fields.next()?.parse().ok()?;
        if event_type != EV_KEY || fields.next().is_some() {
            return None;
        }
        Some(Self(code))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_key_entry() {
        assert_eq!(KeyCode::parse_spruce("1 305"), Some(KeyCode::new(305)));
    }

    #[test]
    fn trims_surrounding_whitespace() {
        assert_eq!(
            KeyCode::parse_spruce("  1   304 \r"),
            Some(KeyCode::new(304))
        );
    }

    #[test]
    fn rejects_analog_entries() {
        assert_eq!(KeyCode::parse_spruce("3 2 255"), None);
    }

    #[test]
    fn rejects_other_event_types() {
        assert_eq!(KeyCode::parse_spruce("3 305"), None);
    }

    #[test]
    fn rejects_named_keys_and_empty_input() {
        assert_eq!(KeyCode::parse_spruce("enter_pressed"), None);
        assert_eq!(KeyCode::parse_spruce(""), None);
    }

    #[test]
    fn rejects_negative_and_oversized_codes() {
        assert_eq!(KeyCode::parse_spruce("1 -1"), None);
        assert_eq!(KeyCode::parse_spruce("1 65536"), None);
    }
}
