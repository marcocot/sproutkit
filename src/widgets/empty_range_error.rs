/// A [`NumberPicker`](crate::NumberPicker) range whose minimum is above its
/// maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the range {min}..={max} is empty")]
#[non_exhaustive]
pub struct EmptyRangeError {
    /// The minimum.
    pub min: i64,
    /// The maximum.
    pub max: i64,
}
