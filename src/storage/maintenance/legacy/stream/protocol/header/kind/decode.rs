use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::protocol::header::kind::LegacyStreamKind;

impl LegacyStreamKind {
    pub(in crate::storage::maintenance::legacy::stream) fn decode(
        value: u8,
    ) -> Result<Self, FixedControlError> {
        [Self::Association, Self::Staging, Self::Backup]
            .get(usize::from(value.wrapping_sub(1)))
            .copied()
            .ok_or(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ))
    }
}
