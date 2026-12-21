//! Hello Sprout: a small spruceOS app that counts to 20 on spruce's own screens.
//!
//! Package it with `example-app/build-app.sh` and run it from the Apps menu; see the README next
//! to this crate.

#[cfg(target_os = "linux")]
mod app {
    use sproutkit::{Confirmation, KeepAwake, SpruceEnvironment};
    use std::{error::Error, path::PathBuf, thread::sleep, time::Duration};

    const STEPS: u8 = 20;
    const DEFAULT_STEP_MS: u64 = 500;

    pub fn main() {
        let env = match SpruceEnvironment::from_process_env() {
            Ok(env) => env,
            Err(err) => {
                eprintln!("hello-sprout: {err}");
                std::process::exit(2);
            }
        };
        if let Err(err) = run(&env) {
            eprintln!("hello-sprout: {err}");
            std::process::exit(1);
        }
    }

    fn run(env: &SpruceEnvironment) -> Result<(), Box<dyn Error>> {
        let screen = env.screen();
        let mut prompt = env.prompt()?;

        screen.image_and_text(&icon_path()?, "Hello Sprout")?;
        sleep(Duration::from_secs(2));

        screen.message("Count to 20?\nA: yes, B: no")?;
        if prompt.confirm(None)? != Confirmation::Confirmed {
            screen.message("Maybe next time")?;
            sleep(Duration::from_secs(2));
            return Ok(());
        }

        let pause = step_pause();
        {
            // Held for the count only, so the device can still idle off on the last screen.
            let _awake = KeepAwake::start("hello-sprout")?;
            for step in 1..=STEPS {
                let percent = step * (100 / STEPS);
                screen.progress("Counting", percent, Some(&format!("{step}/{STEPS}")))?;
                sleep(pause);
            }
        }

        screen.message("Done counting!\nPress A to exit")?;
        prompt.acknowledge()?;
        Ok(())
    }

    // A longer pause lets a device test outlast spruce's idle shutdown.
    fn step_pause() -> Duration {
        let millis = std::env::var("HELLO_SPROUT_STEP_MS")
            .ok()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(DEFAULT_STEP_MS);
        Duration::from_millis(millis)
    }

    // The launcher puts the icon next to the binary.
    fn icon_path() -> std::io::Result<PathBuf> {
        let exe = std::env::current_exe()?;
        let dir = exe.parent().map(PathBuf::from).unwrap_or_default();
        Ok(dir.join("icon.png"))
    }
}

#[cfg(target_os = "linux")]
fn main() {
    app::main();
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("hello-sprout runs on a spruceOS handheld.");
}
