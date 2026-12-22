//! Runs the shipped launcher against a fake SD card.
#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Sandbox {
    root: PathBuf,
    app: PathBuf,
    log: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("sproutkit-launcher-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let sdcard = root.join("sdcard");
        let scripts = sdcard.join("spruce/scripts");
        let app = sdcard.join("App/Probe");
        let bin = root.join("bin");
        for dir in [&scripts, &app, &bin] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::copy(
            "tests/fixtures/launcher/helperFunctions.sh",
            scripts.join("helperFunctions.sh"),
        )
        .unwrap();
        fs::copy("launcher/launch.sh", app.join("launch.sh")).unwrap();
        write_executable(
            &app.join("probe"),
            "#!/bin/sh\necho probe-ran >>\"$STUB_LOG\"\necho probe-stderr >&2\nenv\n",
        );
        write_executable(
            &bin.join("sleep"),
            "#!/bin/sh\necho \"sleep $*\" >>\"$STUB_LOG\"\n",
        );
        let log = root.join("log");
        Self { root, app, log }
    }

    fn run(&self, version: &str, hosted: bool) -> Output {
        let path = format!("{}:/usr/bin:/bin", self.root.join("bin").display());
        let mut command = Command::new("sh");
        command
            .arg(self.app.join("launch.sh"))
            .env_clear()
            .env("PATH", path)
            .env("SPROUTKIT_SDCARD", self.root.join("sdcard"))
            .env("STUB_VERSION", version)
            .env("STUB_LOG", &self.log);
        if hosted {
            command.env("PYUI_HOSTS_MESSAGES", "1");
        }
        command.output().unwrap()
    }

    fn log(&self) -> String {
        fs::read_to_string(&self.log).unwrap_or_default()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn write_executable(path: &Path, body: &str) {
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn exports_keys_on_4_7_0() {
    let sandbox = Sandbox::new("exports");
    let output = sandbox.run("4.7.0", false);
    assert!(output.status.success());
    let env = String::from_utf8(output.stdout).unwrap();
    assert!(env.contains("SPROUTKIT_CONFIRM_KEYS=1 305;\n"), "{env}");
    assert!(env.contains("SPROUTKIT_CANCEL_KEYS=1 304;\n"), "{env}");
    assert!(env.contains("PYUI_MESSAGE_PORT=50980\n"), "{env}");
    assert!(
        env.contains("EVENT_PATH_READ_INPUTS_SPRUCE=/dev/input/event4\n"),
        "{env}"
    );
    assert!(env.contains("B_START=1 315\n"), "{env}");
    assert!(sandbox.log().contains("start_pyui_message_writer 1\n"));
}

#[test]
fn exports_the_d_pad() {
    let sandbox = Sandbox::new("d-pad");
    let output = sandbox.run("4.7.0", false);
    assert!(output.status.success());
    let env = String::from_utf8(output.stdout).unwrap();
    assert!(env.contains("SPROUTKIT_UP_KEYS=3 17 -1;\n"), "{env}");
    assert!(env.contains("SPROUTKIT_DOWN_KEYS=3 17 1;\n"), "{env}");
    assert!(env.contains("SPROUTKIT_LEFT_KEYS=3 16 -1;\n"), "{env}");
    assert!(
        env.contains("SPROUTKIT_RIGHT_KEYS=3 16 1;1 307;\n"),
        "{env}"
    );
}

#[test]
fn keeps_stderr_in_a_log_next_to_the_binary() {
    let sandbox = Sandbox::new("stderr");
    assert!(sandbox.run("4.7.0", false).status.success());
    let log = fs::read_to_string(sandbox.app.join("probe.log")).unwrap();
    assert_eq!(log, "probe-stderr\n");
}

#[test]
fn accepts_4_10_0() {
    let sandbox = Sandbox::new("newer");
    assert!(sandbox.run("4.10.0", false).status.success());
    assert!(sandbox.log().contains("probe-ran"));
}

#[test]
fn refuses_4_6_2() {
    let sandbox = Sandbox::new("refuses");
    let output = sandbox.run("4.6.2", false);
    assert_eq!(output.status.code(), Some(1));
    let log = sandbox.log();
    assert!(!log.contains("probe-ran"), "{log}");
    assert!(log.contains("display_image_and_text"), "{log}");
    assert!(
        log.contains("This app needs spruce 4.7.0 or newer."),
        "{log}"
    );
    assert!(log.contains("sleep 5"), "{log}");
}

#[test]
fn refuses_unknown_version() {
    let sandbox = Sandbox::new("unknown");
    let output = sandbox.run("0", false);
    assert_eq!(output.status.code(), Some(1));
    assert!(!sandbox.log().contains("probe-ran"));
}

#[test]
fn skips_writer_when_hosted() {
    let sandbox = Sandbox::new("hosted");
    assert!(sandbox.run("4.7.0", true).status.success());
    let log = sandbox.log();
    assert!(!log.contains("start_pyui_message_writer"), "{log}");
    assert!(log.contains("probe-ran"));
}
