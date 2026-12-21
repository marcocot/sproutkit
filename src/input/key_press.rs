use super::KeyCode;

/// One key event read from the input device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyPress {
    /// The key the event is about.
    pub code: KeyCode,
    /// 1 for a press, 0 for a release and 2 for a repeat.
    pub value: i32,
}
