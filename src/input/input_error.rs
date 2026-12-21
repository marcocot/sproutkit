use std::io;
use std::path::PathBuf;

use super::KeyRole;

/// Why reading keys failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum InputError {
    /// The input device could not be opened.
    #[error("cannot open input device {}", path.display())]
    Open {
        /// The device path that failed to open.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },
    /// The input device stopped delivering events.
    #[error("the input device was disconnected")]
    Disconnected,
    /// A key set holds no usable keys.
    #[error("no usable keys configured for the {role} role")]
    NoUsableKeys {
        /// The role with no keys.
        role: KeyRole,
    },
}
