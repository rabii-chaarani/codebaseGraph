use crate::storage::locks::{FileIdentity, FixedControlError, FixedControlProblem};
use crate::storage::maintenance::{MaintenanceCursor, CURSOR_BYTES};
use crate::storage::maintenance_admission::RootOriginBinding;
use crate::storage::maintenance_generation_gate::Origin;

use super::root_action::CompletionEvidence;

pub(super) struct Record {
    pub(super) managed: FileIdentity,
    pub(super) removed: FileIdentity,
    pub(super) proof_digest: [u8; 32],
    pub(super) cursor: MaintenanceCursor,
}

impl Record {
    pub(super) fn evidence(&self) -> CompletionEvidence<'_> {
        CompletionEvidence {
            managed: self.managed,
            removed: self.removed,
            proof_digest: self.proof_digest,
            cursor: &self.cursor,
        }
    }
}

pub(super) fn decode(bytes: &[u8], incarnation: [u8; 32]) -> Result<Record, FixedControlError> {
    if bytes.len() != 72 + CURSOR_BYTES {
        return Err(invalid_record());
    }
    let id = |offset| {
        FileIdentity::from_fixed_words(
            u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap()),
            u64::from_le_bytes(bytes[offset + 8..offset + 16].try_into().unwrap()),
        )
    };
    Ok(Record {
        managed: id(8),
        removed: id(24),
        proof_digest: bytes[40..72].try_into().unwrap(),
        cursor: MaintenanceCursor::decode(bytes[72..].try_into().unwrap(), incarnation)
            .map_err(|_| invalid_record())?,
    })
}

pub(super) fn verify(
    record: &Record,
    origin: &Origin,
    scope: RootOriginBinding,
) -> Result<(), FixedControlError> {
    if origin.managed != record.managed
        || origin.directory != record.removed
        || RootOriginBinding::from(origin.scope) != scope
    {
        return Err(invalid_record());
    }
    Ok(())
}

fn invalid_record() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}
