use std::fs::{self, DirBuilder};
use std::io::{self, ErrorKind};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use super::OptionList;

const JSON_NAME: &str = "options.json";
static NEXT: AtomicU32 = AtomicU32::new(0);

/// A private temporary folder with the JSON and images of one option list,
/// removed when dropped.
#[derive(Debug)]
pub(crate) struct OptionFolder {
    path: PathBuf,
}

impl OptionFolder {
    pub(crate) fn create(list: &OptionList) -> io::Result<Self> {
        let folder = Self { path: fresh_dir()? };
        let images = folder.path.join("Imgs");
        for item in list.items() {
            if let Some(image) = item.image() {
                fs::create_dir_all(&images)?;
                // PyUI looks for `Imgs/<label>.png`, then `.qoi`.
                let name = format!("{}.{}", item.label(), extension(image));
                fs::copy(image, images.join(name))?;
            }
        }
        fs::write(folder.json_path(), list.to_json())?;
        Ok(folder)
    }

    pub(crate) fn json_path(&self) -> PathBuf {
        self.path.join(JSON_NAME)
    }

    /// Leaves the folder in place, for a list `PyUI` still shows.
    pub(crate) fn keep(self) {
        std::mem::forget(self);
    }
}

impl Drop for OptionFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn extension(image: &Path) -> &'static str {
    let qoi = image
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("qoi"));
    if qoi { "qoi" } else { "png" }
}

fn fresh_dir() -> io::Result<PathBuf> {
    let base = std::env::temp_dir();
    loop {
        let path = base.join(format!(
            "sproutkit-options-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OptionItem;

    #[test]
    fn writes_the_json_and_removes_the_folder_on_drop() {
        let folder = OptionFolder::create(&OptionList::new(["a"]).unwrap()).unwrap();
        let json = folder.json_path();
        assert_eq!(fs::read_to_string(&json).unwrap(), r#"{"a":"0"}"#);
        drop(folder);
        assert!(!json.parent().unwrap().exists());
    }

    #[test]
    fn keep_leaves_the_folder() {
        let folder = OptionFolder::create(&OptionList::new(["a"]).unwrap()).unwrap();
        let dir = folder.path.clone();
        folder.keep();
        assert!(dir.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_missing_image_is_an_error_and_leaves_nothing() {
        let before = NEXT.load(Ordering::Relaxed);
        let list = OptionList::new([OptionItem::new("a").with_image("/nonexistent/sproutkit.png")])
            .unwrap();
        assert!(OptionFolder::create(&list).is_err());
        let leftover =
            std::env::temp_dir().join(format!("sproutkit-options-{}-{before}", std::process::id()));
        assert!(!leftover.exists());
    }

    #[test]
    fn images_keep_qoi_and_default_to_png() {
        assert_eq!(extension(Path::new("a.QOI")), "qoi");
        assert_eq!(extension(Path::new("a.png")), "png");
        assert_eq!(extension(Path::new("a")), "png");
    }
}
