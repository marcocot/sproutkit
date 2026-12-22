//! Shows `PyUI`'s own list and says which item was picked.
//!
//! Run it from spruce's launcher, which sets up its environment; see example-app/ for how to
//! package it.

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use sproutkit::{Choice, OptionItem, OptionList};

    let env = sproutkit::SpruceEnvironment::from_process_env()?;
    let screen = env.screen();
    let mut prompt = env.prompt()?;

    let fruit = ["Apple", "Banana", "Cherry"];
    let list = OptionList::new([
        OptionItem::new(fruit[0]).with_description("Crisp"),
        OptionItem::new(fruit[1]).with_description("Soft"),
        OptionItem::new(fruit[2]).with_description("Small"),
    ])?;
    let answer = match screen.option_list(&list, None)? {
        Choice::Picked(index) => format!("You picked {}", fruit[index]),
        Choice::BackedOut => "You backed out".to_owned(),
        Choice::TimedOut => "Timed out".to_owned(),
    };

    screen.message(&format!("{answer}\nPress A to exit"))?;
    prompt.acknowledge()?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This example runs on a spruceOS handheld.");
}
