use std::path::PathBuf;

use super::EnvironmentError;
use crate::{ButtonSet, KeyCode, KeySet};
#[cfg(target_os = "linux")]
use crate::{EventDevice, InputError, MessageSocket, Prompt, Screen};

const MESSAGE_PORT: &str = "PYUI_MESSAGE_PORT";
const HOSTS_MESSAGES: &str = "PYUI_HOSTS_MESSAGES";
const EVENT_PATH: &str = "EVENT_PATH_READ_INPUTS_SPRUCE";
const CONFIRM_KEYS: &str = "SPROUTKIT_CONFIRM_KEYS";
const CANCEL_KEYS: &str = "SPROUTKIT_CANCEL_KEYS";
const UP_KEYS: &str = "SPROUTKIT_UP_KEYS";
const DOWN_KEYS: &str = "SPROUTKIT_DOWN_KEYS";
const LEFT_KEYS: &str = "SPROUTKIT_LEFT_KEYS";
const RIGHT_KEYS: &str = "SPROUTKIT_RIGHT_KEYS";
const START_KEY: &str = "B_START";
const DEFAULT_MESSAGE_PORT: u16 = 50980;

/// The settings spruce's launcher exports to the apps it starts.
///
/// `launcher/launch.sh` sets the variables this reads; an app started any other
/// way fails with [`EnvironmentError::Missing`].
///
/// The fields are public to read. Build one with
/// [`SpruceEnvironment::from_process_env`] or [`SpruceEnvironment::from_vars`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SpruceEnvironment {
    /// The port of `PyUI`'s message socket.
    pub message_port: u16,
    /// Whether `PyUI`'s menu started this app itself and shows its messages,
    /// as it does when the app's `config.json` sets `"launchInPyUI": true`.
    /// `PyUI` then ignores [`Command::ExitApp`](crate::Command::ExitApp).
    pub hosted: bool,
    /// The evdev device that delivers the buttons.
    pub event_path: PathBuf,
    /// The keys that confirm, which the launcher reads from spruce's
    /// `buttons_acting_as 1`.
    pub confirm_keys: KeySet,
    /// The keys that cancel, which the launcher reads from spruce's
    /// `buttons_acting_as 2`.
    pub cancel_keys: KeySet,
    /// The Start key, when the device has one.
    pub start_key: Option<KeyCode>,
    /// The buttons that act as up, which the launcher reads from spruce's
    /// `buttons_acting_as 7`. Empty when the launcher did not export them,
    /// as an older copy of `launch.sh` does not.
    pub up_keys: ButtonSet,
    /// The buttons that act as down (`buttons_acting_as 8`), or empty.
    pub down_keys: ButtonSet,
    /// The buttons that act as left (`buttons_acting_as 9`), or empty.
    pub left_keys: ButtonSet,
    /// The buttons that act as right (`buttons_acting_as 10`), or empty.
    pub right_keys: ButtonSet,
}

impl SpruceEnvironment {
    /// Reads the settings from the process environment.
    ///
    /// # Errors
    ///
    /// See [`SpruceEnvironment::from_vars`].
    pub fn from_process_env() -> Result<Self, EnvironmentError> {
        Self::from_vars(|name| std::env::var(name).ok())
    }

    /// Reads the settings through `get`, which looks a variable up by name.
    ///
    /// # Errors
    ///
    /// Returns [`EnvironmentError::Missing`] for an absent or empty required
    /// variable, [`EnvironmentError::InvalidPort`] for a bad port, and
    /// [`EnvironmentError::UnsupportedInputMapping`] when a keys variable
    /// holds no numeric key codes. The d-pad variables are optional: an
    /// absent or unusable one leaves its set empty.
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Result<Self, EnvironmentError> {
        let message_port = match get(MESSAGE_PORT) {
            None => DEFAULT_MESSAGE_PORT,
            Some(value) if value.is_empty() => DEFAULT_MESSAGE_PORT,
            Some(value) => value
                .trim()
                .parse()
                .map_err(|_| EnvironmentError::InvalidPort { value })?,
        };
        let hosted = get(HOSTS_MESSAGES).is_some_and(|value| !value.is_empty());
        let event_path = required(&get, EVENT_PATH)?.into();
        let confirm_keys = key_set(&get, CONFIRM_KEYS)?;
        let cancel_keys = key_set(&get, CANCEL_KEYS)?;
        let start_key = get(START_KEY).and_then(|value| KeyCode::parse_spruce(&value));
        let buttons = |variable| ButtonSet::parse_list(&get(variable).unwrap_or_default());
        Ok(Self {
            message_port,
            hosted,
            event_path,
            confirm_keys,
            cancel_keys,
            start_key,
            up_keys: buttons(UP_KEYS),
            down_keys: buttons(DOWN_KEYS),
            left_keys: buttons(LEFT_KEYS),
            right_keys: buttons(RIGHT_KEYS),
        })
    }

    /// Returns a screen that talks to `PyUI` on the exported port.
    #[cfg(target_os = "linux")]
    #[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
    #[must_use]
    pub fn screen(&self) -> Screen {
        Screen::new(MessageSocket::new(self.message_port))
    }

    /// Opens the input device and returns a prompt over the exported keys,
    /// d-pad included.
    ///
    /// Each call opens the device again, so create one prompt and reuse it.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::Open`] when the device cannot be opened.
    #[cfg(target_os = "linux")]
    #[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
    pub fn prompt(&self) -> Result<Prompt<EventDevice>, InputError> {
        Ok(Prompt::new(
            EventDevice::open(&self.event_path)?,
            self.confirm_keys.clone(),
            self.cancel_keys.clone(),
            self.start_key,
        )?
        .with_directions(
            self.up_keys.clone(),
            self.down_keys.clone(),
            self.left_keys.clone(),
            self.right_keys.clone(),
        ))
    }
}

fn required(
    get: &impl Fn(&str) -> Option<String>,
    variable: &'static str,
) -> Result<String, EnvironmentError> {
    get(variable)
        .filter(|value| !value.is_empty())
        .ok_or(EnvironmentError::Missing { variable })
}

fn key_set(
    get: &impl Fn(&str) -> Option<String>,
    variable: &'static str,
) -> Result<KeySet, EnvironmentError> {
    let value = required(get, variable)?;
    let keys = KeySet::parse_list(&value);
    if keys.is_empty() {
        return Err(EnvironmentError::UnsupportedInputMapping { variable, value });
    }
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::InputEvent;

    fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    const BASE: [(&str, &str); 3] = [
        ("EVENT_PATH_READ_INPUTS_SPRUCE", "/dev/input/event4"),
        ("SPROUTKIT_CONFIRM_KEYS", "1 305"),
        ("SPROUTKIT_CANCEL_KEYS", "1 304"),
    ];

    fn with(extra: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
        let mut all = BASE.to_vec();
        all.extend_from_slice(extra);
        all
    }

    #[test]
    fn port_defaults_to_50980() {
        let env = SpruceEnvironment::from_vars(vars(&BASE)).unwrap();
        assert_eq!(env.message_port, 50980);
        assert!(!env.hosted);
        assert_eq!(env.start_key, None);
    }

    #[test]
    fn empty_port_uses_default() {
        let env = SpruceEnvironment::from_vars(vars(&with(&[("PYUI_MESSAGE_PORT", "")]))).unwrap();
        assert_eq!(env.message_port, 50980);
    }

    #[test]
    fn hosted_when_var_set() {
        let env = SpruceEnvironment::from_vars(vars(&with(&[
            ("PYUI_HOSTS_MESSAGES", "1"),
            ("PYUI_MESSAGE_PORT", "4242"),
        ])))
        .unwrap();
        assert!(env.hosted);
        assert_eq!(env.message_port, 4242);
    }

    #[test]
    fn missing_event_path() {
        let err = SpruceEnvironment::from_vars(vars(&BASE[1..])).unwrap_err();
        assert_eq!(
            err,
            EnvironmentError::Missing {
                variable: "EVENT_PATH_READ_INPUTS_SPRUCE"
            }
        );
    }

    #[test]
    fn bad_port() {
        for value in ["abc", "70000", "-1"] {
            let err = SpruceEnvironment::from_vars(vars(&with(&[("PYUI_MESSAGE_PORT", value)])))
                .unwrap_err();
            assert_eq!(
                err,
                EnvironmentError::InvalidPort {
                    value: value.into()
                }
            );
        }
    }

    #[test]
    fn miyoo_names_unsupported() {
        let pairs = [
            ("EVENT_PATH_READ_INPUTS_SPRUCE", "/dev/input/event0"),
            ("SPROUTKIT_CONFIRM_KEYS", "A"),
            ("SPROUTKIT_CANCEL_KEYS", "B"),
        ];
        let err = SpruceEnvironment::from_vars(vars(&pairs)).unwrap_err();
        assert_eq!(
            err,
            EnvironmentError::UnsupportedInputMapping {
                variable: "SPROUTKIT_CONFIRM_KEYS",
                value: "A".into()
            }
        );
    }

    #[test]
    fn smart_pro_s_values_parse() {
        let env = SpruceEnvironment::from_vars(vars(&with(&[("B_START", "1 315")]))).unwrap();
        assert_eq!(env.event_path, PathBuf::from("/dev/input/event4"));
        assert!(env.confirm_keys.contains(KeyCode::new(305)));
        assert!(env.cancel_keys.contains(KeyCode::new(304)));
        assert_eq!(env.start_key, Some(KeyCode::new(315)));
    }

    #[test]
    fn trailing_semicolon_is_fine() {
        let pairs = [
            ("EVENT_PATH_READ_INPUTS_SPRUCE", "/dev/input/event4"),
            ("SPROUTKIT_CONFIRM_KEYS", "1 305;"),
            ("SPROUTKIT_CANCEL_KEYS", "1 304"),
        ];
        let env = SpruceEnvironment::from_vars(vars(&pairs)).unwrap();
        assert_eq!(env.confirm_keys.len(), 1);
    }

    #[test]
    fn directions_are_empty_when_not_exported() {
        let env = SpruceEnvironment::from_vars(vars(&BASE)).unwrap();
        for keys in [
            &env.up_keys,
            &env.down_keys,
            &env.left_keys,
            &env.right_keys,
        ] {
            assert!(keys.is_empty());
        }
    }

    #[test]
    fn smart_pro_s_directions_parse() {
        let env = SpruceEnvironment::from_vars(vars(&with(&[
            ("SPROUTKIT_UP_KEYS", "3 17 -1;"),
            ("SPROUTKIT_DOWN_KEYS", "3 17 1;"),
            ("SPROUTKIT_LEFT_KEYS", "3 16 -1;"),
            ("SPROUTKIT_RIGHT_KEYS", "3 16 1;1 307;"),
        ])))
        .unwrap();
        assert!(env.up_keys.is_pressed_by(InputEvent::new(3, 17, -1)));
        assert!(env.down_keys.is_pressed_by(InputEvent::new(3, 17, 1)));
        assert!(env.left_keys.is_pressed_by(InputEvent::new(3, 16, -1)));
        assert_eq!(env.right_keys.len(), 2);
    }

    #[test]
    fn named_directions_are_not_an_error() {
        let env =
            SpruceEnvironment::from_vars(vars(&with(&[("SPROUTKIT_UP_KEYS", "B_UP")]))).unwrap();
        assert!(env.up_keys.is_empty());
    }

    #[test]
    fn empty_keys_variable_is_missing() {
        let pairs = [
            ("EVENT_PATH_READ_INPUTS_SPRUCE", "/dev/input/event4"),
            ("SPROUTKIT_CONFIRM_KEYS", ""),
            ("SPROUTKIT_CANCEL_KEYS", "1 304"),
        ];
        let err = SpruceEnvironment::from_vars(vars(&pairs)).unwrap_err();
        assert_eq!(
            err,
            EnvironmentError::Missing {
                variable: "SPROUTKIT_CONFIRM_KEYS"
            }
        );
    }
}
