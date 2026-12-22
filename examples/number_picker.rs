//! Lets the player pick a number with the d-pad and shows it.
//!
//! Run it from spruce's launcher, which sets up its environment; see example-app/ for how to
//! package it.

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use sproutkit::NumberPicker;

    let env = sproutkit::SpruceEnvironment::from_process_env()?;
    let screen = env.screen();
    let mut prompt = env.prompt()?;

    let picker = NumberPicker::new("How many players?", 1..=4)?;
    let answer = match picker.show(&screen, &mut prompt)? {
        Some(players) => format!("{players} players"),
        None => "Cancelled".to_owned(),
    };

    screen.message(&format!("{answer}\nPress A to exit"))?;
    prompt.acknowledge()?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This example runs on a spruceOS handheld.");
}
