use super::{KeyCode, KeyPress};

const EV_KEY: u16 = 1;
const TIMEVAL_SIZE: usize = 2 * size_of::<usize>();
pub(crate) const RECORD_SIZE: usize = TIMEVAL_SIZE + 8;

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn decode(bytes: &[u8]) -> Option<KeyPress> {
    if bytes.len() < RECORD_SIZE {
        return None;
    }
    let kind = u16::from_ne_bytes(bytes.get(TIMEVAL_SIZE..TIMEVAL_SIZE + 2)?.try_into().ok()?);
    let code = u16::from_ne_bytes(
        bytes
            .get(TIMEVAL_SIZE + 2..TIMEVAL_SIZE + 4)?
            .try_into()
            .ok()?,
    );
    let value = i32::from_ne_bytes(bytes.get(TIMEVAL_SIZE + 4..RECORD_SIZE)?.try_into().ok()?);
    (kind == EV_KEY).then_some(KeyPress {
        code: KeyCode::new(code),
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(kind: u16, code: u16, value: i32) -> Vec<u8> {
        let mut bytes = vec![0_u8; TIMEVAL_SIZE];
        bytes.extend_from_slice(&kind.to_ne_bytes());
        bytes.extend_from_slice(&code.to_ne_bytes());
        bytes.extend_from_slice(&value.to_ne_bytes());
        bytes
    }

    #[test]
    fn decodes_a_key_record() {
        assert_eq!(
            decode(&record(1, 305, 1)),
            Some(KeyPress {
                code: KeyCode::new(305),
                value: 1
            })
        );
    }

    #[test]
    fn decodes_a_release() {
        assert_eq!(
            decode(&record(1, 305, 0)),
            Some(KeyPress {
                code: KeyCode::new(305),
                value: 0
            })
        );
    }

    #[test]
    fn ignores_other_event_types() {
        assert_eq!(decode(&record(3, 2, 255)), None);
    }

    #[test]
    fn rejects_a_short_slice() {
        assert_eq!(decode(&record(1, 305, 1)[..RECORD_SIZE - 1]), None);
        assert_eq!(decode(&[]), None);
    }
}
