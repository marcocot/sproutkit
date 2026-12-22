use std::ops::RangeInclusive;

use super::EmptyRangeError;

#[cfg(target_os = "linux")]
use super::with_retries::with_retries;
#[cfg(target_os = "linux")]
use crate::{InputError, KeyRole, KeySource, Prompt, Screen, WidgetError};

/// A whole number chosen with the d-pad, shown on a `MESSAGE` screen as a
/// title over `<  value  >`.
///
/// Left and Down step down, Right and Up step up, and the value stays within
/// the range. A returns the value, B returns nothing.
///
/// ```no_run
/// # #[cfg(target_os = "linux")]
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use sproutkit::{NumberPicker, SpruceEnvironment};
///
/// let env = SpruceEnvironment::from_process_env()?;
/// let mut prompt = env.prompt()?;
/// let picker = NumberPicker::new("Games to keep", 10..=200)?
///     .with_step(10)
///     .with_value(50);
/// if let Some(count) = picker.show(&env.screen(), &mut prompt)? {
///     println!("keeping {count} games");
/// }
/// # Ok(())
/// # }
/// # #[cfg(not(target_os = "linux"))]
/// # fn main() {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberPicker {
    title: String,
    min: i64,
    max: i64,
    step: u64,
    value: i64,
}

impl NumberPicker {
    /// Creates a picker over `range` that starts at its lowest value and
    /// steps by 1.
    ///
    /// # Errors
    ///
    /// Returns [`EmptyRangeError`] when the range is empty, that is when its
    /// start is above its end.
    pub fn new(
        title: impl Into<String>,
        range: RangeInclusive<i64>,
    ) -> Result<Self, EmptyRangeError> {
        let (min, max) = range.into_inner();
        if min > max {
            return Err(EmptyRangeError { min, max });
        }
        Ok(Self {
            title: title.into(),
            min,
            max,
            step: 1,
            value: min,
        })
    }

    /// Sets how much one press changes the value. Zero is raised to 1.
    #[must_use]
    pub fn with_step(mut self, step: u64) -> Self {
        self.step = step.max(1);
        self
    }

    /// Sets the value shown first. A value outside the range starts at the
    /// nearest end.
    #[must_use]
    pub fn with_value(mut self, value: i64) -> Self {
        self.value = value.clamp(self.min, self.max);
        self
    }

    /// The text shown for `value`.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn screen_text(&self, value: i64) -> String {
        format!("{}\n\n<  {value}  >", self.title)
    }

    /// One step down from `value`, no lower than the minimum.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn lower(&self, value: i64) -> i64 {
        value.saturating_sub_unsigned(self.step).max(self.min)
    }

    /// One step up from `value`, no higher than the maximum.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn higher(&self, value: i64) -> i64 {
        value.saturating_add_unsigned(self.step).min(self.max)
    }

    /// Shows the picker and returns the chosen value, or `None` when the
    /// player pressed B.
    ///
    /// Only presses count, not held buttons, so pick a step that keeps the
    /// range a few dozen presses wide.
    ///
    /// # Errors
    ///
    /// Before anything is shown: returns [`WidgetError::ListStillOpen`] while
    /// an option list that timed out is still on the screen, and
    /// [`WidgetError::Input`] with [`InputError::NoUsableKeys`] when the
    /// prompt has neither Left nor Down (role [`KeyRole::Left`]), or neither
    /// Right nor Up (role [`KeyRole::Right`]). Returns [`WidgetError::Transport`] when the screen does not
    /// reach `PyUI` after three tries, and [`WidgetError::Input`] when the
    /// buttons stop delivering.
    #[cfg(target_os = "linux")]
    #[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
    pub fn show<S: KeySource>(
        &self,
        screen: &Screen,
        prompt: &mut Prompt<S>,
    ) -> Result<Option<i64>, WidgetError> {
        if screen.has_open_list() {
            return Err(WidgetError::ListStillOpen);
        }
        for (role, either, or) in [
            (KeyRole::Left, KeyRole::Left, KeyRole::Down),
            (KeyRole::Right, KeyRole::Right, KeyRole::Up),
        ] {
            if !prompt.has_keys(either) && !prompt.has_keys(or) {
                return Err(InputError::NoUsableKeys { role }.into());
            }
        }
        let mut value = self.value;
        with_retries(|| screen.message(&self.screen_text(value)))?;
        loop {
            let Some(role) = prompt.next_button(None)? else {
                continue;
            };
            let stepped = match role {
                KeyRole::Confirm => return Ok(Some(value)),
                KeyRole::Cancel => return Ok(None),
                KeyRole::Left | KeyRole::Down => self.lower(value),
                KeyRole::Right | KeyRole::Up => self.higher(value),
            };
            if stepped != value {
                value = stepped;
                with_retries(|| screen.message(&self.screen_text(value)))?;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_title_over_the_value() {
        let picker = NumberPicker::new("Volume", 0..=10).unwrap();
        assert_eq!(picker.screen_text(7), "Volume\n\n<  7  >");
    }

    #[test]
    fn steps_stay_in_the_range() {
        let picker = NumberPicker::new("n", -5..=12).unwrap().with_step(5);
        assert_eq!(picker.higher(5), 10);
        assert_eq!(picker.higher(10), 12);
        assert_eq!(picker.lower(0), -5);
        assert_eq!(picker.lower(-3), -5);
    }

    #[test]
    fn steps_saturate_at_the_limits_of_i64() {
        let picker = NumberPicker::new("n", i64::MIN..=i64::MAX)
            .unwrap()
            .with_step(u64::MAX);
        assert_eq!(picker.higher(0), i64::MAX);
        assert_eq!(picker.lower(0), i64::MIN);
    }

    #[test]
    fn an_empty_range_is_refused() {
        let (min, max) = (5, 4);
        assert_eq!(
            NumberPicker::new("n", min..=max),
            Err(EmptyRangeError { min: 5, max: 4 })
        );
        assert!(NumberPicker::new("n", 4..=4).is_ok());
    }

    #[test]
    fn the_first_value_is_clamped() {
        let picker = NumberPicker::new("n", 0..=20).unwrap();
        assert_eq!(picker.clone().with_value(99).value, 20);
        assert_eq!(picker.with_value(-1).value, 0);
    }

    #[test]
    fn zero_step_is_raised_to_one() {
        assert_eq!(
            NumberPicker::new("n", 0..=9)
                .unwrap()
                .with_step(0)
                .higher(3),
            4
        );
    }
}

#[cfg(test)]
#[cfg(target_os = "linux")]
mod show_tests {
    use super::*;
    use crate::MessageSocket;
    use crate::pyui::test_listener::bind_free_port;
    use crate::widgets::test_pad::{
        A, B, DOWN, LEFT, RIGHT, ScriptedPad, UP, key, messages, pad, without_directions,
    };
    use crate::{ButtonSet, Directions, InputEvent};

    fn shown(
        picker: &NumberPicker,
        prompt: &mut Prompt<ScriptedPad>,
    ) -> (Result<Option<i64>, WidgetError>, Vec<String>) {
        let (port, listener) = bind_free_port();
        let result = picker.show(&Screen::new(MessageSocket::new(port)), prompt);
        (result, messages(&listener))
    }

    fn texts(values: &[i64]) -> Vec<String> {
        values
            .iter()
            .map(|value| format!("Count\n\n<  {value}  >"))
            .collect()
    }

    #[test]
    fn a_returns_the_value_after_steps() {
        let picker = NumberPicker::new("Count", 0..=20)
            .unwrap()
            .with_step(5)
            .with_value(10);
        let events: Vec<InputEvent> = vec![RIGHT, UP, UP, LEFT, DOWN, DOWN, key(A)];
        let (result, shown) = shown(&picker, &mut pad(events));
        assert_eq!(result.unwrap(), Some(5));
        // The second Up hits the top, so nothing is redrawn for it.
        assert_eq!(shown, texts(&[10, 15, 20, 15, 10, 5]));
    }

    #[test]
    fn b_returns_nothing() {
        let picker = NumberPicker::new("Count", 0..=20).unwrap();
        let (result, shown) = shown(&picker, &mut pad(vec![RIGHT, key(B)]));
        assert_eq!(result.unwrap(), None);
        assert_eq!(shown, texts(&[0, 1]));
    }

    #[test]
    fn the_first_value_is_clamped() {
        let picker = NumberPicker::new("Count", 0..=20).unwrap().with_value(99);
        let (result, shown) = shown(&picker, &mut pad(vec![key(A)]));
        assert_eq!(result.unwrap(), Some(20));
        assert_eq!(shown, texts(&[20]));
    }

    #[test]
    fn a_missing_d_pad_is_refused_before_showing() {
        let picker = NumberPicker::new("Count", 0..=20).unwrap();
        let (result, shown) = shown(&picker, &mut without_directions(Vec::new()));
        assert!(matches!(
            result,
            Err(WidgetError::Input(InputError::NoUsableKeys {
                role: KeyRole::Left
            }))
        ));
        assert_eq!(shown, Vec::<String>::new());
    }

    #[test]
    fn up_and_down_alone_are_enough() {
        let mut prompt = without_directions(vec![UP, key(A)]).with_directions(Directions {
            up: ButtonSet::parse_list("3 17 -1"),
            down: ButtonSet::parse_list("3 17 1"),
            left: ButtonSet::default(),
            right: ButtonSet::default(),
        });
        let picker = NumberPicker::new("Count", 0..=20).unwrap();
        let (result, _) = shown(&picker, &mut prompt);
        assert_eq!(result.unwrap(), Some(1));
    }

    #[test]
    fn a_missing_step_up_names_right() {
        let mut prompt = without_directions(Vec::new()).with_directions(Directions {
            up: ButtonSet::default(),
            down: ButtonSet::parse_list("3 17 1"),
            left: ButtonSet::default(),
            right: ButtonSet::default(),
        });
        let picker = NumberPicker::new("Count", 0..=20).unwrap();
        let (result, _) = shown(&picker, &mut prompt);
        assert!(matches!(
            result,
            Err(WidgetError::Input(InputError::NoUsableKeys {
                role: KeyRole::Right
            }))
        ));
    }
}
