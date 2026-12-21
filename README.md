# sproutkit

[![CI](https://github.com/marcocot/sproutkit/actions/workflows/ci.yml/badge.svg)](https://github.com/marcocot/sproutkit/actions/workflows/ci.yml)
[![Coverage](https://coveralls.io/repos/github/marcocot/sproutkit/badge.svg?branch=main)](https://coveralls.io/github/marcocot/sproutkit?branch=main)
[![crates.io](https://img.shields.io/crates/v/sproutkit)](https://crates.io/crates/sproutkit)
[![docs.rs](https://img.shields.io/docsrs/sproutkit)](https://docs.rs/sproutkit)
[![License](https://img.shields.io/crates/l/sproutkit)](#license)
[![MSRV](https://img.shields.io/badge/rustc-1.85+-blue)](Cargo.toml)

sproutkit lets a Rust program running on a spruceOS handheld use spruce's own screens. spruce draws its menus and dialogs with a Python UI called PyUI, which takes commands over a local socket. This crate sends those commands (messages, images with a caption, progress bars, counters), reads the buttons from the input device, and provides a guard that keeps the device awake during long work.

sproutkit is unofficial. It is not affiliated with or endorsed by the spruce team.

## Support

It needs spruce 4.7.0 or newer. The launcher checks the version and shows a message on older releases instead of starting your app.

0.1.0 was checked against spruce 4.7.0 (contract suite, and on a TrimUI Smart Pro S).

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

`launch.sh` and `config.json` come from [`launcher/`](launcher/). Copy `launch.sh` and set `APP_BINARY` to the name of your binary; if you leave it empty it uses the folder name in lower case. The launcher also keeps the app's stderr in `<binary>.log` next to it, overwritten on every start. The launcher sets the message port, the input device and the confirm and cancel buttons. For a full walk-through from a build to a running app, see [`example-app/README.md`](example-app/README.md). [`examples/`](examples/) has one small program per screen.

## Not covered yet

- Option lists, where the player picks from a menu and the app reads the choice back.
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
