use std::path::{Path, PathBuf};

/// One row of an [`OptionList`](crate::OptionList): a label, and optionally a
/// line of description and an image.
///
/// ```
/// use sproutkit::OptionItem;
///
/// let item = OptionItem::new("Count to 20")
///     .with_description("Shows a progress bar")
///     .with_image("/mnt/SDCARD/App/MyApp/count.png");
/// assert_eq!(item.label(), "Count to 20");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionItem {
    label: String,
    description: Option<String>,
    image: Option<PathBuf>,
}

impl OptionItem {
    /// Creates a row that shows `label`.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
            image: None,
        }
    }

    /// Adds the text `PyUI` shows while the row is selected.
    #[must_use]
    pub fn with_description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Adds an image `PyUI` shows next to the list while the row is selected.
    /// Use a PNG, or a QOI file with the `.qoi` extension.
    #[must_use]
    pub fn with_image(mut self, path: impl Into<PathBuf>) -> Self {
        self.image = Some(path.into());
        self
    }

    /// The label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The description, if any.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The image, if any.
    #[must_use]
    pub fn image(&self) -> Option<&Path> {
        self.image.as_deref()
    }
}

impl From<&str> for OptionItem {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

impl From<String> for OptionItem {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}
