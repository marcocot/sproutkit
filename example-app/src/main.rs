//! Hello Sprout: a small spruceOS app that shows what sproutkit can do on spruce's own screens.
//!
//! It opens on `PyUI`'s own list, which leads to a count to 20 on a progress bar, a text read a page
//! at a time, a number picker, and a splash with a yes/no question. Package it with `example-app/build-app.sh` and run it from the
//! Apps menu; see the README next to this crate.

#[cfg(target_os = "linux")]
mod app {
    use sproutkit::{
        Choice, Confirmation, EventDevice, KeepAwake, NumberPicker, OptionItem, OptionList,
        PagedText, Prompt, Screen, SpruceEnvironment,
    };
    use std::{error::Error, path::PathBuf, thread::sleep, time::Duration};

    const STEPS: u8 = 20;
    const DEFAULT_STEP_MS: u64 = 500;
    const COUNT: usize = 0;
    const READ: usize = 1;
    const PICK: usize = 2;
    const ASK: usize = 3;

    const STORY: &str = "Hello Sprout is written in Rust and draws nothing itself. Every \
        screen you see comes from PyUI, the program that draws spruce's own menus. The app \
        sends PyUI a short message over a local socket, and PyUI does the rest.\n\n\
        This text is longer than one screen, so it is split into pages. Press right, down or A \
        to turn to the next page, and left or up to go back. B closes it from any page, and A \
        closes it on the last one.\n\n\
        The list you came from is PyUI's own list too. The app writes the items to a small file, \
        PyUI shows them, and when you pick one PyUI writes the answer back for the app to read. \
        The buttons are read straight from the input device, so a button remapped in spruce's \
        settings keeps its new role here.\n\n\
        When you are done reading, press B, or A on this last page, to go back to the list.";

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
        let menu = menu()?;

        loop {
            match screen.option_list(&menu, None)? {
                Choice::Picked(COUNT) => count(&screen, &mut prompt)?,
                Choice::Picked(READ) => PagedText::new(STORY).show(&screen, &mut prompt)?,
                Choice::Picked(PICK) => pick(&screen, &mut prompt)?,
                Choice::Picked(ASK) => ask(&screen, &mut prompt)?,
                _ => break,
            }
        }
        screen.message("Goodbye")?;
        sleep(Duration::from_secs(1));
        Ok(())
    }

    fn menu() -> Result<OptionList, Box<dyn Error>> {
        let icon = icon_path()?;
        // In the order of COUNT, READ, PICK and ASK.
        let items = [
            ("Count to 20", "A progress bar that counts to 20"),
            ("Read a long text", "A text shown a page at a time"),
            ("Pick a number", "Choose a number with the d-pad"),
            (
                "Splash and question",
                "An image with a caption, then yes or no",
            ),
        ];
        let list = OptionList::new(items.map(|(label, description)| {
            OptionItem::new(label)
                .with_description(description)
                .with_image(&icon)
        }))?;
        Ok(list)
    }

    fn count(screen: &Screen, prompt: &mut Prompt<EventDevice>) -> Result<(), Box<dyn Error>> {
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
        screen.message("Done counting!\nPress A to go back")?;
        prompt.acknowledge()?;
        Ok(())
    }

    fn pick(screen: &Screen, prompt: &mut Prompt<EventDevice>) -> Result<(), Box<dyn Error>> {
        let picker = NumberPicker::new("Pick a number", 0..=100)?
            .with_step(5)
            .with_value(50);
        let answer = match picker.show(screen, prompt)? {
            Some(number) => format!("You picked {number}"),
            None => "No number picked".to_owned(),
        };
        screen.message(&format!("{answer}\nPress A to go back"))?;
        prompt.acknowledge()?;
        Ok(())
    }

    fn ask(screen: &Screen, prompt: &mut Prompt<EventDevice>) -> Result<(), Box<dyn Error>> {
        screen.image_and_text(&icon_path()?, "Hello Sprout")?;
        sleep(Duration::from_secs(2));
        screen.message("Do you like sprouts?\nA: yes, B: no")?;
        let answer = match prompt.confirm(None)? {
            Confirmation::Confirmed => "Good to hear",
            Confirmation::Cancelled => "Maybe next time",
            Confirmation::TimedOut => "No answer",
        };
        screen.message(answer)?;
        sleep(Duration::from_secs(2));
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
