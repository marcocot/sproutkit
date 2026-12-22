/// How an option list ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Choice {
    /// The player picked the item at this position, from 0.
    Picked(usize),
    /// The player pressed B to leave the list.
    BackedOut,
    /// The timeout ran out first. The list is still on the screen.
    TimedOut,
}
