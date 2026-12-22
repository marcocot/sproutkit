/// Why an [`OptionList`](crate::OptionList) was refused.
///
/// `PyUI` reads the list from a JSON object keyed by label, so it would merge
/// rows with the same label, turn a `/` into a submenu and treat some labels
/// as settings. sproutkit refuses those lists instead.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OptionListError {
    /// The list has no items.
    #[error("an option list needs at least one item")]
    Empty,
    /// An item's label is empty or only whitespace.
    #[error("item {index} has an empty label")]
    EmptyLabel {
        /// The position of the item, from 0.
        index: usize,
    },
    /// A label contains `/`, which `PyUI` reads as a submenu.
    #[error("the label {label:?} contains '/', which PyUI turns into a submenu")]
    SlashInLabel {
        /// The label.
        label: String,
    },
    /// A label is one of the keys `PyUI` reserves for settings.
    #[error("the label {label:?} is reserved by PyUI")]
    ReservedLabel {
        /// The label.
        label: String,
    },
    /// A label contains a NUL byte, which no file name can hold.
    #[error("the label {label:?} contains a NUL byte")]
    NulInLabel {
        /// The label.
        label: String,
    },
    /// A label is longer than 251 bytes, so `<label>.png`, the name `PyUI`
    /// looks for an item's image under, is not a valid file name.
    #[error("the label {label:?} is longer than 251 bytes")]
    LabelTooLong {
        /// The label.
        label: String,
    },
    /// Two items have the same label.
    #[error("the label {label:?} appears more than once")]
    DuplicateLabel {
        /// The label.
        label: String,
    },
}
