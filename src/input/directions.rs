use super::ButtonSet;

/// The buttons of a d-pad, one set per direction.
///
/// An empty set leaves its direction without a button.
///
/// ```
/// use sproutkit::{ButtonSet, Directions};
///
/// // The TrimUI Smart Pro S reports its d-pad as a hat axis.
/// let pad = Directions {
///     up: ButtonSet::parse_list("3 17 -1"),
///     down: ButtonSet::parse_list("3 17 1"),
///     left: ButtonSet::parse_list("3 16 -1"),
///     right: ButtonSet::parse_list("3 16 1"),
/// };
/// assert!(Directions::default().up.is_empty());
/// # let _ = pad;
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Directions {
    /// The buttons that act as up.
    pub up: ButtonSet,
    /// The buttons that act as down.
    pub down: ButtonSet,
    /// The buttons that act as left.
    pub left: ButtonSet,
    /// The buttons that act as right.
    pub right: ButtonSet,
}
