use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

const DEFAULT_SDCARD: &str = "/mnt/SDCARD";
const POLL: Duration = Duration::from_millis(100);

/// `PyUI`'s `selection.txt`, where an option list writes what the player picked.
#[derive(Debug, Clone)]
pub(crate) struct SelectionFile {
    path: PathBuf,
}

impl SelectionFile {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// `App/PyUI/selection.txt` on the card: under `SPROUTKIT_SDCARD`, as
    /// for the launcher, or under `/mnt/SDCARD`.
    pub(crate) fn on_card() -> Self {
        Self::new(path_on_card(std::env::var("SPROUTKIT_SDCARD").ok()))
    }

    pub(crate) fn clear(&self) -> io::Result<()> {
        match fs::remove_file(&self.path) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Waits for a non-empty value, or `None` once `deadline` passes.
    pub(crate) fn wait(&self, deadline: Option<Instant>) -> io::Result<Option<String>> {
        loop {
            match fs::read_to_string(&self.path) {
                Ok(text) if !text.trim().is_empty() => return Ok(Some(text.trim().to_owned())),
                // PyUI creates the file before it writes the value.
                Ok(_) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            let pause = match deadline {
                None => POLL,
                Some(end) => {
                    let left = end.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return Ok(None);
                    }
                    left.min(POLL)
                }
            };
            sleep(pause);
        }
    }
}

fn path_on_card(sdcard: Option<String>) -> PathBuf {
    let root = sdcard
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_SDCARD.to_owned());
    PathBuf::from(root).join("App/PyUI/selection.txt")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_path_follows_the_override() {
        assert_eq!(
            path_on_card(Some("/card".into())),
            PathBuf::from("/card/App/PyUI/selection.txt")
        );
        let default = PathBuf::from("/mnt/SDCARD/App/PyUI/selection.txt");
        assert_eq!(path_on_card(None), default);
        assert_eq!(path_on_card(Some(String::new())), default);
    }

    #[test]
    fn clearing_a_missing_file_is_fine() {
        SelectionFile::new(PathBuf::from("/nonexistent/sproutkit/selection.txt"))
            .clear()
            .unwrap();
    }

    #[test]
    fn wait_gives_up_at_the_deadline() {
        let file = SelectionFile::new(PathBuf::from("/nonexistent/sproutkit/selection.txt"));
        let started = Instant::now();
        let deadline = Some(started + Duration::from_millis(150));
        assert_eq!(file.wait(deadline).unwrap(), None);
        assert!(started.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn wait_returns_the_trimmed_value() {
        let path =
            std::env::temp_dir().join(format!("sproutkit-selection-{}.txt", std::process::id()));
        fs::write(&path, "3\n").unwrap();
        let value = SelectionFile::new(path.clone()).wait(None).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(value.as_deref(), Some("3"));
    }
}
