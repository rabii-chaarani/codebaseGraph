use super::BackupProgress;
use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::protocol::header::{
    kind::LegacyStreamKind, wire::read,
};

impl BackupProgress {
    pub(in crate::storage::maintenance) fn decode(bytes: &[u8]) -> Result<Self, FixedControlError> {
        let state = read::state(bytes)?;
        if state.identity.kind != LegacyStreamKind::Backup {
            return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
        }
        Ok(Self {
            cursor: bytes[16..1121].try_into().unwrap(),
            committed_end: state.extent.committed.offset,
            done: state.intent.done(),
        })
    }
}
