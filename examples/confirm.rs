//! Asks a yes/no question with the device's buttons and shows the answer.
//!
//! Run it from spruce's launcher, which sets up its environment; see example-app/ for how to package it.

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use sproutkit::Confirmation;
    use std::{thread::sleep, time::Duration};

    let env = sproutkit::SpruceEnvironment::from_process_env()?;
    let screen = env.screen();
    let mut prompt = env.prompt()?;

    screen.message("Continue?")?;
    let answer = match prompt.confirm(None)? {
        Confirmation::Confirmed => "Confirmed",
        Confirmation::Cancelled => "Cancelled",
        Confirmation::TimedOut => "Timed out",
    };

    screen.message(answer)?;
    sleep(Duration::from_secs(2));
    screen.message("Press A to exit")?;
    prompt.acknowledge()?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This example runs on a spruceOS handheld.");
}
