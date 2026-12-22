# sproutkit

[![CI](https://github.com/marcocot/sproutkit/actions/workflows/ci.yml/badge.svg)](https://github.com/marcocot/sproutkit/actions/workflows/ci.yml)
[![Coverage](https://coveralls.io/repos/github/marcocot/sproutkit/badge.svg?branch=main)](https://coveralls.io/github/marcocot/sproutkit?branch=main)
[![crates.io](https://img.shields.io/crates/v/sproutkit)](https://crates.io/crates/sproutkit)
[![docs.rs](https://img.shields.io/docsrs/sproutkit)](https://docs.rs/sproutkit)
[![License](https://img.shields.io/crates/l/sproutkit)](#license)
[![MSRV](https://img.shields.io/badge/rustc-1.85+-blue)](Cargo.toml)

sproutkit lets a Rust program running on a spruceOS handheld use spruce's own screens. spruce draws its menus and dialogs with a Python UI called PyUI, which takes commands over a local socket. This crate sends those commands (messages, images with a caption, progress bars, counters, PyUI's own option list), reads the buttons and the d-pad from the input device, and provides a guard that keeps the device awake during long work. On top of those it has three small widgets: an option list, a text read a page at a time, and a number picker.

sproutkit is unofficial. It is not affiliated with or endorsed by the spruce team.

## Support

It needs spruce 4.7.0 or newer. The launcher checks the version and shows a message on older releases instead of starting your app.

It has been tried with spruce 4.7.0 on a TrimUI Smart Pro S, the widgets and the d-pad included. The contract tests compare the bytes of each command sproutkit sends with the bytes spruce's own shell functions send for it, and record hashes of the two PyUI files that read those commands, so CI notices when spruce changes them. They do not check what ends up on the screen.

The TrimUI Smart Pro S is the only device it has been tested on. Other spruce devices are untested; the Miyoo A30 is built in CI but has not been run. The Miyoo Mini is not supported. Screens and buttons work on Linux only. The protocol types also build on macOS, so you can work on them there.

spruce can also run an app from inside PyUI's menu when the app's `config.json` sets `"launchInPyUI": true`. The launcher and the crate handle that mode, but it has not been tried on a device yet, so the shipped `config.json` leaves it off.

If you try it on another device, please fill in a [device report](https://github.com/marcocot/sproutkit/issues/new?template=device_report.yml).

## Quick start

```sh
cargo add sproutkit
```

```rust,no_run
use std::{thread::sleep, time::Duration};
use sproutkit::{Confirmation, SpruceEnvironment};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = SpruceEnvironment::from_process_env()?;
    let screen = env.screen();
    let mut prompt = env.prompt()?;

    screen.message("Count to 20?\nA for yes, B for no")?;
    if prompt.confirm(None)? == Confirmation::Confirmed {
        for step in 0..=20u8 {
            screen.progress("Counting", step * 5, None)?;
            sleep(Duration::from_millis(250));
        }
    }
    Ok(())
}
```

A prompt only counts a button pressed after it asks, so a press made while the app was busy cannot answer the next question. Releases and the repeats of a held button do not count either, with one exception: on handhelds that report Start only when it is let go, that release dismisses a message.

This runs on the handheld, on Linux. [`examples/`](examples/) shows how to gate `main` with `cfg` so the same file also builds on macOS.

`from_process_env` reads variables that spruce's launcher exports, so the program has to be started through `launch.sh`. The app is a folder on the SD card:

```text
App/MyApp/
  launch.sh
  config.json
  icon.png
  my-app
```

`launch.sh` and `config.json` come from [`launcher/`](launcher/). Copy `launch.sh` and set `APP_BINARY` to the name of your binary; if you leave it empty it uses the folder name in lower case. The launcher also keeps the app's stderr in `<binary>.log` next to it, overwritten on every start. The launcher sets the message port, the input device, the confirm and cancel buttons and the d-pad. A `launch.sh` copied from 0.1.0 does not export the d-pad, so copy it again to use the number picker. For a full walk-through from a build to a running app, see [`example-app/README.md`](example-app/README.md). [`examples/`](examples/) has one small program per screen.

## Widgets

Each widget uses only screens spruce already has. The examples assume `screen` and `prompt` from the quick start.

### Option list

`Screen::option_list` shows PyUI's own list, the one spruce uses for its menus, and waits until the player picks an item or backs out with B. An item has a label and, if you like, a description shown while it is selected and an image.

```rust,ignore
use sproutkit::{Choice, OptionItem, OptionList};

let list = OptionList::new([
    OptionItem::new("Sync now").with_description("Download what changed"),
    OptionItem::new("Settings").with_image("/mnt/SDCARD/App/MyApp/gear.png"),
])?;
match screen.option_list(&list, None)? {
    Choice::Picked(0) => println!("sync"),
    Choice::Picked(_) => println!("settings"),
    _ => println!("left the list"),
}
```

PyUI reads the list from a JSON object keyed by label, so `OptionList::new` refuses an empty list, empty or repeated labels, labels with a `/` (PyUI would make a submenu of them) or a NUL byte, labels longer than 251 bytes (the image file name would not fit) and the labels PyUI keeps for itself (`descriptions`, `icons`, `devices`, `min_cfw_version`). The answer comes back through `App/PyUI/selection.txt` on the card.

While the list is up PyUI takes no other command. If you pass a timeout and it runs out, the list stays on screen until the player answers it. Until then the screen refuses another list and the other widgets with `WidgetError::ListStillOpen`, so an old answer can never be taken for a new one. `Screen::wait_for_open_list` keeps waiting for that answer.

### Paged text

`PagedText` shows text that does not fit on one message. It wraps the text, splits it into pages and adds a `page 2/5` line. Right, down and A turn the page, left and up go back, and B closes it (so does A on the last page).

```rust,ignore
use sproutkit::PagedText;

let notes = "A long release note that goes on for several screens ...";
PagedText::new(notes).show(&screen, &mut prompt)?;
```

It assumes 40 characters a line and 8 lines a page, which fit the TrimUI Smart Pro S with spruce's default theme. On another screen or theme, change them with `with_columns` and `with_lines_per_page`.

### Number picker

`NumberPicker` asks for a whole number in a range. `NumberPicker::new` refuses a range whose start is above its end. It shows a title over `<  50  >`; left and down step down, right and up step up, A returns the number and B returns `None`.

```rust,ignore
use sproutkit::NumberPicker;

let picker = NumberPicker::new("Games to keep", 10..=200)?.with_step(10).with_value(50);
if let Some(count) = picker.show(&screen, &mut prompt)? {
    println!("keeping {count} games");
}
```

It needs a d-pad. Most devices report theirs as a hat axis (`3 16 -1` in spruce's settings); sproutkit reads both that and plain keys. On a device where the launcher found no d-pad, `show` returns an error before drawing anything. `Prompt::next_button` gives you the same buttons if you want to build something of your own.

## Not covered yet

- Submenus in option lists, and the icons PyUI can show next to an item.
- Reading the buttons while the app does long work, for example to cancel a download.
- LEDs and spruce settings.
- A project template or command-line tool to create apps. You copy `example-app/` for now.
- Drawing your own graphics. That is deliberate, since the point is to use spruce's UI.
- Anything on spruce older than 4.7.0.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

See [CONTRIBUTING.md](CONTRIBUTING.md) to get started.
