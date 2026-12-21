/// How a confirmation prompt ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmation {
    /// A confirm key was pressed.
    Confirmed,
    /// A cancel key was pressed.
    Cancelled,
    /// The timeout ran out first.
    TimedOut,
}
