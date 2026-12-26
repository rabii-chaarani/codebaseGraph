use super::{identity_from, number, ControlFailure};
use crate::storage::locks::FileIdentity;

pub(super) fn decode(bytes: &[u8]) -> Result<Option<FileIdentity>, ControlFailure> {
    match number(&bytes[128..136]) {
        0 if bytes[136..152].iter().all(|b| *b == 0) => Ok(None),
        1 => Ok(Some(identity_from(&bytes[136..152]))),
        _ => Err(ControlFailure::Version),
    }
}
