use super::{Button, InputEvent};

/// A set of buttons parsed from a spruce `.cfg` list, without duplicates.
///
/// Unlike a [`KeySet`](crate::KeySet), it also takes axis positions, which is
/// how most devices report their d-pad.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ButtonSet(Vec<Button>);

impl ButtonSet {
    /// Parses a list of entries separated by `;` or newlines.
    ///
    /// Entries [`Button::parse_spruce`] rejects are skipped.
    #[must_use]
    pub fn parse_list(list: &str) -> Self {
        let mut buttons = Vec::new();
        for button in list.split([';', '\n']).filter_map(Button::parse_spruce) {
            if !buttons.contains(&button) {
                buttons.push(button);
            }
        }
        Self(buttons)
    }

    /// Returns whether `event` presses one of the buttons.
    #[must_use]
    pub fn is_pressed_by(&self, event: InputEvent) -> bool {
        self.0.iter().any(|button| button.is_pressed_by(event))
    }

    /// Returns whether the set holds no buttons.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns how many distinct buttons the set holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_keys_and_axis_positions() {
        let set = ButtonSet::parse_list("3 17 -1;1 307;B_UP;3 17 -1\n1 103 1;");
        assert_eq!(set.len(), 3);
        assert!(set.is_pressed_by(InputEvent::new(3, 17, -1)));
        assert!(set.is_pressed_by(InputEvent::new(1, 307, 1)));
        assert!(set.is_pressed_by(InputEvent::new(1, 103, 1)));
        assert!(!set.is_pressed_by(InputEvent::new(3, 17, 1)));
    }

    #[test]
    fn names_give_an_empty_set() {
        assert!(ButtonSet::parse_list("B_UP").is_empty());
        assert!(ButtonSet::parse_list("").is_empty());
    }
}
