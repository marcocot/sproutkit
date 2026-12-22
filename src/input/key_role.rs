use std::fmt;

/// What a set of keys is for in a [`Prompt`](crate::Prompt), and which one
/// [`Prompt::next_button`](crate::Prompt::next_button) saw pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum KeyRole {
    /// The keys that answer yes.
    Confirm,
    /// The keys that answer no.
    Cancel,
    /// Up on the d-pad.
    Up,
    /// Down on the d-pad.
    Down,
    /// Left on the d-pad.
    Left,
    /// Right on the d-pad.
    Right,
}

impl fmt::Display for KeyRole {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Confirm => "confirm",
            Self::Cancel => "cancel",
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::KeyRole;

    #[test]
    fn displays_in_lower_case() {
        assert_eq!(KeyRole::Confirm.to_string(), "confirm");
        assert_eq!(KeyRole::Cancel.to_string(), "cancel");
        assert_eq!(KeyRole::Up.to_string(), "up");
        assert_eq!(KeyRole::Down.to_string(), "down");
        assert_eq!(KeyRole::Left.to_string(), "left");
        assert_eq!(KeyRole::Right.to_string(), "right");
    }
}
