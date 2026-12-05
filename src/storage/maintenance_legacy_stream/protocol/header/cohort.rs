use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::protocol::frame::kind::LegacyFrameKind;
use crate::storage::maintenance_legacy_stream::protocol::header::{
    phase::Phase, record::LegacyStreamHeader,
};

impl LegacyStreamHeader {
    pub(crate) fn before_native_cohort(&self) -> Result<Self, FixedControlError> {
        if !self.identity.is_association() {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        if self.intent.phase == Phase::Done {
            return Ok(*self);
        }
        if self.intent.phase != Phase::AppendIntent
            || self.intent.kind != LegacyFrameKind::NativeCohort
        {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        let mut original = *self;
        original.intent.phase = Phase::Done;
        original.intent.kind = LegacyFrameKind::AssociationCheckpoint;
        original.intent.len = 0;
        original.intent.digest = [0; 32];
        Ok(original)
    }
}
