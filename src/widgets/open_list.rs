use std::io;
use std::time::Instant;

use super::{OptionFolder, SelectionFile};
use crate::{Choice, WidgetError};

const EXIT_SELECTION: &str = "EXIT";

/// An option list `PyUI` shows and the player has not answered yet, with the
/// files it reads. The files are removed once the answer is taken.
#[derive(Debug)]
pub(crate) struct OpenList {
    folder: OptionFolder,
    selection: SelectionFile,
    len: usize,
}

impl OpenList {
    pub(crate) fn new(folder: OptionFolder, selection: SelectionFile, len: usize) -> Self {
        Self {
            folder,
            selection,
            len,
        }
    }

    /// Waits for `PyUI`'s answer, or `None` once `deadline` passes.
    pub(crate) fn wait(&self, deadline: Option<Instant>) -> io::Result<Option<String>> {
        self.selection.wait(deadline)
    }

    /// Reads `value` as this list's answer and removes the list's files.
    pub(crate) fn choice(self, value: String) -> Result<Choice, WidgetError> {
        drop(self.folder);
        if value == EXIT_SELECTION {
            return Ok(Choice::BackedOut);
        }
        match value.parse::<usize>() {
            Ok(index) if index < self.len => Ok(Choice::Picked(index)),
            _ => Err(WidgetError::UnexpectedSelection { value }),
        }
    }
}
