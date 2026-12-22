//! Shows a long text a page at a time.
//!
//! Run it from spruce's launcher, which sets up its environment; see example-app/ for how to
//! package it.

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use sproutkit::PagedText;

    let env = sproutkit::SpruceEnvironment::from_process_env()?;
    let mut prompt = env.prompt()?;

    let text = "Line after line of text. ".repeat(40);
    PagedText::new(text).show(&env.screen(), &mut prompt)?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This example runs on a spruceOS handheld.");
}
