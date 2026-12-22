//! Write apps for spruceOS handhelds in Rust and show spruce's own screens
//! instead of drawing your own.
//!
//! spruce draws its menus and dialogs with a Python UI called `PyUI`, which
//! accepts commands on a local socket. sproutkit sends those commands for you
//! (messages, images with a caption, progress bars and counters), reads the
//! device's buttons from the input device, and keeps the handheld awake during
//! long work. Your app never opens a framebuffer or links a graphics library.
//!
//! Three widgets are built from those screens: [`OptionList`], shown with
//! `Screen::option_list`, is `PyUI`'s own menu; [`PagedText`] shows long text a
//! page at a time; [`NumberPicker`] asks for a number with the d-pad.
//!
//! This crate is unofficial and not affiliated with the spruce team. It
//! supports spruce 4.7.0 and later and has been tested on the `TrimUI` Smart Pro
//! S; other devices are untested and the Miyoo Mini is not supported. Screens
//! and buttons work on Linux only, though the protocol types build everywhere.
//!
//! ```no_run
//! # #[cfg(target_os = "linux")]
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use std::{thread::sleep, time::Duration};
//! use sproutkit::{Confirmation, SpruceEnvironment};
//!
//! let env = SpruceEnvironment::from_process_env()?;
//! let screen = env.screen();
//! let mut prompt = env.prompt()?;
//!
//! screen.message("Count to 20?\nA for yes, B for no")?;
//! if prompt.confirm(None)? == Confirmation::Confirmed {
//!     for step in 0..=20u8 {
//!         screen.progress("Counting", step * 5, None)?;
//!         sleep(Duration::from_millis(250));
//!     }
//! }
//! # Ok(())
//! # }
//! # #[cfg(not(target_os = "linux"))]
//! # fn main() {}
//! ```

#![cfg_attr(docsrs, feature(doc_cfg))]

mod awake;
mod environment;
mod input;
mod widgets;
mod wire;

#[cfg(target_os = "linux")]
mod display;
#[cfg(target_os = "linux")]
mod pyui;

pub use awake::KeepAwake;
pub use environment::{EnvironmentError, SpruceEnvironment};
pub use input::{
    Button, ButtonSet, Confirmation, Directions, InputError, InputEvent, KeyCode, KeyPress,
    KeyRole, KeySet, KeySource, Prompt,
};

#[cfg(target_os = "linux")]
pub use input::EventDevice;
pub use widgets::{
    Choice, EmptyRangeError, NumberPicker, OptionItem, OptionList, OptionListError, PagedText,
};
pub use wire::Command;

#[cfg(target_os = "linux")]
pub use pyui::{MessageSocket, TransportError};

#[cfg(target_os = "linux")]
pub use display::Screen;
#[cfg(target_os = "linux")]
pub use widgets::WidgetError;
