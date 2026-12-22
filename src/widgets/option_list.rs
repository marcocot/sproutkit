use std::fmt::Write;

use super::{OptionItem, OptionListError};

const RESERVED: [&str; 4] = ["descriptions", "icons", "devices", "min_cfw_version"];
// A file name holds 255 bytes, and an image is `<label>.png` or `<label>.qoi`.
const LONGEST_LABEL: usize = 255 - ".png".len();

/// The items of a native `PyUI` list, checked so that `PyUI` shows each of them
/// as its own row.
///
/// Show it with [`Screen::option_list`](crate::Screen::option_list).
///
/// ```
/// use sproutkit::{OptionItem, OptionList, OptionListError};
///
/// let list = OptionList::new([
///     OptionItem::new("Count to 20"),
///     OptionItem::new("Read a long text").with_description("Pages with the d-pad"),
/// ])?;
/// assert_eq!(list.items().len(), 2);
///
/// assert_eq!(
///     OptionList::new(["Games/Arcade"]).unwrap_err(),
///     OptionListError::SlashInLabel { label: "Games/Arcade".into() }
/// );
/// # Ok::<(), OptionListError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionList {
    items: Vec<OptionItem>,
}

impl OptionList {
    /// Checks `items` and keeps them in order.
    ///
    /// # Errors
    ///
    /// Returns [`OptionListError::Empty`] for no items, and the other
    /// variants for a label that is empty, contains `/` or a NUL byte, is
    /// longer than 251 bytes, is reserved by `PyUI` (`descriptions`, `icons`,
    /// `devices`, `min_cfw_version`) or appears twice.
    pub fn new<I>(items: I) -> Result<Self, OptionListError>
    where
        I: IntoIterator,
        I::Item: Into<OptionItem>,
    {
        let items: Vec<OptionItem> = items.into_iter().map(Into::into).collect();
        if items.is_empty() {
            return Err(OptionListError::Empty);
        }
        for (index, item) in items.iter().enumerate() {
            let label = item.label();
            if label.trim().is_empty() {
                return Err(OptionListError::EmptyLabel { index });
            }
            if label.contains('/') {
                return Err(OptionListError::SlashInLabel {
                    label: label.into(),
                });
            }
            if label.contains('\0') {
                return Err(OptionListError::NulInLabel {
                    label: label.into(),
                });
            }
            if label.len() > LONGEST_LABEL {
                return Err(OptionListError::LabelTooLong {
                    label: label.into(),
                });
            }
            if RESERVED.contains(&label) {
                return Err(OptionListError::ReservedLabel {
                    label: label.into(),
                });
            }
            if items[..index].iter().any(|other| other.label() == label) {
                return Err(OptionListError::DuplicateLabel {
                    label: label.into(),
                });
            }
        }
        Ok(Self { items })
    }

    /// The items, in the order `PyUI` shows them.
    #[must_use]
    pub fn items(&self) -> &[OptionItem] {
        &self.items
    }

    /// The JSON `PyUI` reads: each label maps to its position, and the
    /// descriptions follow under `descriptions`.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn to_json(&self) -> String {
        let mut entries: Vec<String> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                format!(
                    "{}:{}",
                    json_string(item.label()),
                    json_string(&index.to_string())
                )
            })
            .collect();
        let descriptions: Vec<String> = self
            .items
            .iter()
            .filter_map(|item| {
                let text = item.description()?;
                Some(format!(
                    "{}:{}",
                    json_string(item.label()),
                    json_string(text)
                ))
            })
            .collect();
        if !descriptions.is_empty() {
            entries.push(format!("\"descriptions\":{{{}}}", descriptions.join(",")));
        }
        format!("{{{}}}", entries.join(","))
    }
}

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if u32::from(control) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(control));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_items_in_order() {
        let list = OptionList::new(["b", "a"]).unwrap();
        let labels: Vec<&str> = list.items().iter().map(OptionItem::label).collect();
        assert_eq!(labels, ["b", "a"]);
    }

    #[test]
    fn refuses_an_empty_list() {
        let none: [&str; 0] = [];
        assert_eq!(OptionList::new(none), Err(OptionListError::Empty));
    }

    #[test]
    fn refuses_empty_labels() {
        assert_eq!(
            OptionList::new(["ok", " "]),
            Err(OptionListError::EmptyLabel { index: 1 })
        );
        assert_eq!(
            OptionList::new([""]),
            Err(OptionListError::EmptyLabel { index: 0 })
        );
    }

    #[test]
    fn refuses_slashes() {
        assert_eq!(
            OptionList::new(["a/b"]),
            Err(OptionListError::SlashInLabel {
                label: "a/b".into()
            })
        );
    }

    #[test]
    fn refuses_reserved_labels() {
        for label in RESERVED {
            assert_eq!(
                OptionList::new(["ok", label]),
                Err(OptionListError::ReservedLabel {
                    label: label.into()
                })
            );
        }
        assert!(OptionList::new(["Descriptions"]).is_ok());
    }

    #[test]
    fn refuses_a_nul_byte() {
        assert_eq!(
            OptionList::new(["a\0b"]),
            Err(OptionListError::NulInLabel {
                label: "a\0b".into()
            })
        );
    }

    #[test]
    fn refuses_labels_too_long_for_an_image_file_name() {
        let longest = "\u{e9}".repeat(125) + "a";
        assert_eq!(longest.len(), 251);
        assert!(OptionList::new([longest.as_str()]).is_ok());
        let too_long = longest + "b";
        assert_eq!(
            OptionList::new([too_long.as_str()]),
            Err(OptionListError::LabelTooLong { label: too_long })
        );
    }

    #[test]
    fn refuses_duplicates() {
        assert_eq!(
            OptionList::new(["a", "b", "a"]),
            Err(OptionListError::DuplicateLabel { label: "a".into() })
        );
    }

    #[test]
    fn json_maps_labels_to_positions() {
        let list = OptionList::new(["Count", "Read"]).unwrap();
        assert_eq!(list.to_json(), r#"{"Count":"0","Read":"1"}"#);
    }

    #[test]
    fn json_lists_descriptions() {
        let list = OptionList::new([
            OptionItem::new("Count"),
            OptionItem::new("Read").with_description("Long text"),
        ])
        .unwrap();
        assert_eq!(
            list.to_json(),
            r#"{"Count":"0","Read":"1","descriptions":{"Read":"Long text"}}"#
        );
    }

    #[test]
    fn json_escapes_strings() {
        let list = OptionList::new([
            OptionItem::new("say \"hi\" \\ caf\u{e9}").with_description("a\nb\tc\u{1}")
        ])
        .unwrap();
        assert_eq!(
            list.to_json(),
            "{\"say \\\"hi\\\" \\\\ caf\u{e9}\":\"0\",\"descriptions\":{\"say \\\"hi\\\" \\\\ caf\u{e9}\":\"a\\nb\\tc\\u0001\"}}"
        );
    }
}
