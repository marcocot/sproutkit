use std::time::Duration;

use super::{InputError, KeyPress};

/// Something that delivers key events, such as an input device.
pub trait KeySource {
    /// Waits for the next key event.
    ///
    /// Returns `Ok(None)` when `timeout` runs out first. A `timeout` of
    /// `None` waits until an event arrives. A zero `timeout` must return only an
    /// event that is already waiting: [`Prompt`](crate::Prompt) calls it that
    /// way until it gets `Ok(None)`, to drop presses made before it asked.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::Disconnected`] when the source stops delivering.
    fn next_press(&mut self, timeout: Option<Duration>) -> Result<Option<KeyPress>, InputError>;
}
