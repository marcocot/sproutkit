//! Write apps for spruceOS handhelds in Rust and show spruce's own screens
//! instead of drawing your own.
//!
//! This crate is unofficial and not affiliated with the spruce team.

mod awake;
mod environment;
mod input;
mod wire;

#[cfg(target_os = "linux")]
mod display;
#[cfg(target_os = "linux")]
mod pyui;

pub use awake::KeepAwake;
pub use environment::{EnvironmentError, SpruceEnvironment};
pub use input::{Confirmation, InputError, KeyCode, KeyPress, KeySet, KeySource, Prompt};

#[cfg(target_os = "linux")]
pub use input::EventDevice;
pub use wire::Command;

#[cfg(target_os = "linux")]
pub use pyui::{MessageSocket, TransportError};

#[cfg(target_os = "linux")]
pub use display::Screen;
