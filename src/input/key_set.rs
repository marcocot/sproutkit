use super::KeyCode;

/// A set of keys parsed from a spruce `.cfg` list, without duplicates.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeySet(Vec<KeyCode>);

impl KeySet {
    /// Parses a list of entries separated by `;` or newlines.
    ///
    /// Entries that are not plain key specs are skipped.
    #[must_use]
    pub fn parse_list(list: &str) -> Self {
        let mut codes = Vec::new();
        for code in list.split([';', '\n']).filter_map(KeyCode::parse_spruce) {
            if !codes.contains(&code) {
                codes.push(code);
            }
        }
        Self(codes)
    }

    /// Returns whether `code` is in the set.
    #[must_use]
    pub fn contains(&self, code: KeyCode) -> bool {
        self.0.contains(&code)
    }

    /// Returns whether the set holds no keys.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns how many distinct keys the set holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_valid_entries_and_drops_duplicates() {
        let set = KeySet::parse_list("1 305;3 2 255;enter_pressed;1 305\n1 304");
        assert_eq!(set.len(), 2);
        assert!(set.contains(KeyCode::new(305)));
        assert!(set.contains(KeyCode::new(304)));
        assert!(!set.contains(KeyCode::new(306)));
    }

    #[test]
    fn empty_list_gives_an_empty_set() {
        assert!(KeySet::parse_list("").is_empty());
        assert!(KeySet::parse_list("enter_pressed").is_empty());
    }
}
