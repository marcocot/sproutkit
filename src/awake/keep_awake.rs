use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const DEFAULT_SDCARD: &str = "/mnt/SDCARD";

/// Keeps the handheld from powering off while you do long work.
///
/// spruce turns the device off after a while without button presses. A long
/// download has no button presses, so hold a `KeepAwake` for as long as the
/// work runs. It asks spruce's `long_task.sh` to skip the idle shutdown, and
/// releases the hold when it is dropped. A panic drops it too, unless the
/// binary is built with `panic = "abort"`.
///
/// The hold is one shared flag, not a counter. Do not nest two guards: the
/// first one dropped releases both.
///
/// If the app dies without releasing the hold, spruce clears it as soon as
/// the app exits back to the menu. An app that `PyUI` runs itself
/// (`"launchInPyUI": true`) leaves it set until `PyUI` next exits, or until a
/// reboot.
///
/// ```no_run
/// use sproutkit::KeepAwake;
///
/// # fn main() -> std::io::Result<()> {
/// let _awake = KeepAwake::start("romsync")?;
/// // ... download for as long as it takes ...
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct KeepAwake {
    script: PathBuf,
    name: String,
}

impl KeepAwake {
    /// Starts the hold. `name` is only written to spruce's log.
    ///
    /// The script is `spruce/scripts/long_task.sh` under `SPROUTKIT_SDCARD`,
    /// or under `/mnt/SDCARD` when that variable is unset or empty. The
    /// variable is meant for tests: spruce's own scripts assume `/mnt/SDCARD`.
    ///
    /// # Errors
    ///
    /// Returns an error if the script cannot be run or exits with a failure.
    pub fn start(name: &str) -> io::Result<Self> {
        Self::with_script(&script_path(std::env::var("SPROUTKIT_SDCARD").ok()), name)
    }

    /// Starts the hold with an explicit `long_task.sh`, for tests and unusual
    /// layouts.
    ///
    /// # Errors
    ///
    /// Returns an error if the script cannot be run or exits with a failure.
    pub fn with_script(script: &Path, name: &str) -> io::Result<Self> {
        let status = run(script, "start", name)?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "{} start failed: {status}",
                script.display()
            )));
        }
        Ok(Self {
            script: script.to_path_buf(),
            name: name.to_owned(),
        })
    }
}

impl Drop for KeepAwake {
    fn drop(&mut self) {
        let _ = run(&self.script, "end", &self.name);
    }
}

// Run through `sh` because the executable bit is not reliable on a FAT card.
fn run(script: &Path, action: &str, name: &str) -> io::Result<std::process::ExitStatus> {
    Command::new("sh")
        .arg(script)
        .arg(action)
        .arg(name)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
}

fn script_path(sdcard: Option<String>) -> PathBuf {
    let root = sdcard
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_SDCARD.to_owned());
    PathBuf::from(root).join("spruce/scripts/long_task.sh")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    struct Fixture {
        script: PathBuf,
        log: PathBuf,
    }

    impl Fixture {
        fn new(body: &str) -> Self {
            let id = format!(
                "{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::SeqCst)
            );
            let dir = std::env::temp_dir();
            let script = dir.join(format!("sproutkit-keep-awake-{id}.sh"));
            let log = dir.join(format!("sproutkit-keep-awake-{id}.log"));
            fs::write(&script, body.replace("LOG", log.to_str().unwrap())).unwrap();
            Self { script, log }
        }

        fn recording() -> Self {
            Self::new("echo \"$1 $2\" >> \"LOG\"\n")
        }

        fn log(&self) -> String {
            fs::read_to_string(&self.log).unwrap_or_default()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.script);
            let _ = fs::remove_file(&self.log);
        }
    }

    #[test]
    fn keep_awake_runs_start_then_end_on_drop() {
        let fixture = Fixture::recording();
        let guard = KeepAwake::with_script(&fixture.script, "romsync").unwrap();
        assert_eq!(fixture.log(), "start romsync\n");
        drop(guard);
        assert_eq!(fixture.log(), "start romsync\nend romsync\n");
    }

    #[test]
    fn keep_awake_runs_end_during_a_panic() {
        let fixture = Fixture::recording();
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _guard = KeepAwake::with_script(&fixture.script, "romsync").unwrap();
            panic!("boom");
        }));
        assert!(result.is_err());
        assert_eq!(fixture.log(), "start romsync\nend romsync\n");
    }

    #[test]
    fn keep_awake_fails_when_start_exits_non_zero() {
        let fixture = Fixture::new("echo \"$1\" >> \"LOG\"\nexit 3\n");
        let error = KeepAwake::with_script(&fixture.script, "romsync").unwrap_err();
        assert!(error.to_string().contains("exit status: 3"), "{error}");
        assert_eq!(fixture.log(), "start\n");
    }

    #[test]
    fn keep_awake_fails_when_script_is_missing() {
        let fixture = Fixture::recording();
        fs::remove_file(&fixture.script).unwrap();
        assert!(KeepAwake::with_script(&fixture.script, "romsync").is_err());
    }

    #[test]
    fn script_path_uses_the_override_when_non_empty() {
        assert_eq!(
            script_path(Some("/card".to_owned())),
            PathBuf::from("/card/spruce/scripts/long_task.sh")
        );
    }

    #[test]
    fn script_path_falls_back_to_the_default_card() {
        let expected = PathBuf::from("/mnt/SDCARD/spruce/scripts/long_task.sh");
        assert_eq!(script_path(None), expected);
        assert_eq!(script_path(Some(String::new())), expected);
    }
}
