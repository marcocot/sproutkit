use std::io;

use crate::{InputError, TransportError};

/// Why a widget could not be shown or answered.
#[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WidgetError {
    /// A command did not reach `PyUI`.
    #[error(transparent)]
    Transport(#[from] TransportError),
    /// Reading the buttons failed, or the widget needs a button the device
    /// does not have ([`InputError::NoUsableKeys`]).
    #[error(transparent)]
    Input(#[from] InputError),
    /// Writing an option list's files or reading `PyUI`'s selection failed.
    #[error("option list file error: {0}")]
    Io(#[from] io::Error),
    /// `PyUI`'s `selection.txt` held something other than an item or `EXIT`.
    #[error("PyUI wrote an unexpected selection: {value:?}")]
    UnexpectedSelection {
        /// What the file held.
        value: String,
    },
    /// A number picker's minimum is above its maximum.
    #[error("the range {min}..={max} is empty")]
    EmptyRange {
        /// The minimum.
        min: i64,
        /// The maximum.
        max: i64,
    },
}
