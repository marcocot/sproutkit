/// Why the launcher's environment could not be read.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum EnvironmentError {
    /// A required variable is absent or empty.
    #[error("{variable} is not set; start the app from spruce's launcher")]
    Missing {
        /// The name of the variable.
        variable: &'static str,
    },
    /// `PYUI_MESSAGE_PORT` is not a valid port number.
    #[error("PYUI_MESSAGE_PORT is not a port number: {value:?}")]
    InvalidPort {
        /// The value that failed to parse.
        value: String,
    },
    /// A keys variable holds no key codes, as on devices that report key names.
    #[error("{variable} holds no numeric key codes ({value:?}); this device is not supported")]
    UnsupportedInputMapping {
        /// The name of the variable.
        variable: &'static str,
        /// The value that yielded no keys.
        value: String,
    },
}
