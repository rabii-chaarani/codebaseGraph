use crate::storage::locks::{FixedControlError, FixedControlProblem};

use crate::storage::maintenance_legacy_stream::protocol::header::phase::Phase;

impl Phase {
    pub(in crate::storage::maintenance_legacy_stream) fn decode(
        value: u8,
    ) -> Result<Self, FixedControlError> {
        [
            Self::Running,
            Self::AwaitCheckpoint,
            Self::AppendIntent,
            Self::Done,
            Self::ResetIntent,
        ]
        .get(usize::from(value.wrapping_sub(1)))
        .copied()
        .ok_or(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ))
    }
}
