//! Shows one message on spruce's own screen for three seconds.
//!
//! Run it from spruce's launcher, which sets up its environment; see example-app/ for how to
//! package it.

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{thread::sleep, time::Duration};

    let env = sproutkit::SpruceEnvironment::from_process_env()?;
    let screen = env.screen();

    screen.message("Hello from Rust")?;
    sleep(Duration::from_secs(3));
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This example runs on a spruceOS handheld.");
}
