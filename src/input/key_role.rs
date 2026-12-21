use std::fmt;

/// What a set of keys is for in a [`Prompt`](crate::Prompt).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum KeyRole {
    /// The keys that answer yes.
    Confirm,
    /// The keys that answer no.
    Cancel,
}

impl fmt::Display for KeyRole {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Confirm => "confirm",
            Self::Cancel => "cancel",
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
    }
}
