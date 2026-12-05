use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::protocol::header::{
    phase::Phase, record::LegacyStreamHeader,
};

impl LegacyStreamHeader {
    pub(crate) fn before_native_cohort(&self) -> Result<Self, FixedControlError> {
        if !self.state.identity.is_association() {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        if self.state.intent.phase == Phase::Done {
            return Ok(*self);
        }
        if self.state.intent.phase != Phase::AppendIntent
            || !self.state.intent.frame.kind.is_native_cohort()
        {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        let mut original = *self;
        original.state.intent.restore_association_done();
        Ok(original)
    }
}
