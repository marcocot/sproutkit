use std::collections::VecDeque;
use std::io::Read;
use std::os::unix::net::UnixListener;
use std::time::Duration;

use crate::{
    ButtonSet, Directions, InputError, InputEvent, KeyCode, KeyPress, KeySet, KeySource, Prompt,
};

pub(crate) const A: u16 = 305;
pub(crate) const B: u16 = 304;

/// Delivers the given events one per wait, then reports a disconnect.
pub(crate) struct ScriptedPad(VecDeque<InputEvent>);

impl KeySource for ScriptedPad {
    fn next_press(&mut self, _: Option<Duration>) -> Result<Option<KeyPress>, InputError> {
        unreachable!("Prompt reads through next_event")
    }

    fn next_event(&mut self, timeout: Option<Duration>) -> Result<Option<InputEvent>, InputError> {
        if timeout == Some(Duration::ZERO) {
            return Ok(None);
        }
        self.0.pop_front().map(Some).ok_or(InputError::Disconnected)
    }
}

pub(crate) fn key(code: u16) -> InputEvent {
    InputEvent::new(1, code, 1)
}

pub(crate) const UP: InputEvent = InputEvent::new(3, 17, -1);
pub(crate) const DOWN: InputEvent = InputEvent::new(3, 17, 1);
pub(crate) const LEFT: InputEvent = InputEvent::new(3, 16, -1);
pub(crate) const RIGHT: InputEvent = InputEvent::new(3, 16, 1);

/// A prompt with A, B and a hat d-pad.
pub(crate) fn pad(events: Vec<InputEvent>) -> Prompt<ScriptedPad> {
    without_directions(events).with_directions(Directions {
        up: ButtonSet::parse_list("3 17 -1"),
        down: ButtonSet::parse_list("3 17 1"),
        left: ButtonSet::parse_list("3 16 -1"),
        right: ButtonSet::parse_list("3 16 1"),
    })
}

/// A prompt with only A and B.
pub(crate) fn without_directions(events: Vec<InputEvent>) -> Prompt<ScriptedPad> {
    Prompt::new(
        ScriptedPad(events.into()),
        KeySet::parse_list(&format!("1 {A}")),
        KeySet::parse_list(&format!("1 {B}")),
        Some(KeyCode::new(315)),
    )
    .unwrap()
}

/// The texts of the `MESSAGE` lines received so far, in order.
pub(crate) fn messages(listener: &UnixListener) -> Vec<String> {
    listener.set_nonblocking(true).unwrap();
    let mut texts = Vec::new();
    while let Ok((mut stream, _)) = listener.accept() {
        stream.set_nonblocking(false).unwrap();
        let mut line = String::new();
        stream.read_to_string(&mut line).unwrap();
        let text = line
            .strip_prefix("{\"cmd\":\"MESSAGE\",\"args\":[\"")
            .and_then(|rest| rest.strip_suffix("\"]}\n"))
            .unwrap_or_else(|| panic!("not a MESSAGE line: {line:?}"));
        texts.push(text.replace("\\n", "\n"));
    }
    texts
}
