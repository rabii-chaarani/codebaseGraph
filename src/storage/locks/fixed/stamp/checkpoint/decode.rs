use super::{FixedControlKind, FixedFileStamp};
use crate::storage::locks::{FileIdentity, FixedControlError, FixedControlProblem};

impl FixedFileStamp {
    pub(crate) fn decode_checkpoint(input: &[u8; 80]) -> Result<Self, FixedControlError> {
        if u64::from_le_bytes(input[..8].try_into().unwrap()) != 1
            || input[25..32].iter().any(|b| *b != 0)
        {
            return Err(FixedControlProblem::InvalidRecord.into());
        }
        let kind = match input[24] {
            0 => FixedControlKind::File,
            1 => FixedControlKind::Directory,
            _ => return Err(FixedControlProblem::InvalidRecord.into()),
        };
        let links = u64::from_le_bytes(input[40..48].try_into().unwrap());
        if kind == FixedControlKind::File && links != 1 {
            return Err(FixedControlProblem::Aliased.into());
        }
        let time = |offset| i64::from_le_bytes(input[offset..offset + 8].try_into().unwrap());
        Ok(Self {
            identity: FileIdentity::from_fixed_words(
                u64::from_le_bytes(input[8..16].try_into().unwrap()),
                u64::from_le_bytes(input[16..24].try_into().unwrap()),
            ),
            kind,
            len: u64::from_le_bytes(input[32..40].try_into().unwrap()),
            links,
            modified: [time(48), time(56)],
            changed: [time(64), time(72)],
        })
    }
}
