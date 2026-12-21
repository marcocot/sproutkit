//! Fills a progress bar over five seconds while keeping the device awake.
//!
//! Run it from spruce's launcher, which sets up its environment; see example-app/ for how to package it.

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{thread::sleep, time::Duration};

    let env = sproutkit::SpruceEnvironment::from_process_env()?;
    let screen = env.screen();
    let _awake = sproutkit::KeepAwake::start("progress-example")?;

    for step in 0..=20u8 {
        screen.progress("Working", step * 5, Some(&format!("{step}/20")))?;
        sleep(Duration::from_millis(250));
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This example runs on a spruceOS handheld.");
}
