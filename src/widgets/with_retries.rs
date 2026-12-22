use crate::TransportError;

const ATTEMPTS: usize = 3;

/// Sends a command, trying again when `PyUI` is too busy to take it. A widget
/// whose screen was dropped would show one thing and return another, and an
/// option list that never arrived would be waited for in vain. A send that
/// timed out never reaches `PyUI` later, so trying again cannot show it twice.
pub(crate) fn with_retries(
    mut send: impl FnMut() -> Result<(), TransportError>,
) -> Result<(), TransportError> {
    let mut attempt = 1;
    loop {
        match send() {
            Err(TransportError::TimedOut) if attempt < ATTEMPTS => attempt += 1,
            other => return other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_a_timed_out_send() {
        let mut calls = 0;
        with_retries(|| {
            calls += 1;
            if calls < 3 {
                Err(TransportError::TimedOut)
            } else {
                Ok(())
            }
        })
        .unwrap();
        assert_eq!(calls, 3);
    }

    #[test]
    fn gives_up_after_three_attempts() {
        let mut calls = 0;
        let result = with_retries(|| {
            calls += 1;
            Err(TransportError::TimedOut)
        });
        assert!(matches!(result, Err(TransportError::TimedOut)));
        assert_eq!(calls, 3);
    }

    #[test]
    fn other_errors_are_not_retried() {
        let mut calls = 0;
        let result = with_retries(|| {
            calls += 1;
            Err(TransportError::NoListener { port: 1 })
        });
        assert!(matches!(
            result,
            Err(TransportError::NoListener { port: 1 })
        ));
        assert_eq!(calls, 1);
    }
}
