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
    /// An option list that timed out is still on the screen. See
    /// [`Screen::wait_for_open_list`](crate::Screen::wait_for_open_list).
    #[error("an earlier option list is still on the screen")]
    ListStillOpen,
    /// [`Screen::wait_for_open_list`](crate::Screen::wait_for_open_list) was
    /// called with no option list open.
    #[error("no option list is open")]
    NoOpenList,
}
