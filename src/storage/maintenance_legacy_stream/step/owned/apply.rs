mod admit;

use crate::storage::locks::{FixedControlError, FixedControlProblem, FixedLockedFile};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_stream::step::{
    CommittedLegacyStreamStep, PreparedLegacyStreamStep,
};

impl PreparedLegacyStreamStep {
    pub(crate) fn effects(&self) -> usize {
        self.control.effects() + self.effect.count()
    }

    pub(crate) fn advance(
        &mut self,
        grant: &mut MutationGrant,
    ) -> Result<CommittedLegacyStreamStep, FixedControlError> {
        self.advance_inner(None, grant)
    }

    /// Borrow the genuine outer source role's exclusive root lease.
    pub(crate) fn advance_with_owned_root(
        &mut self,
        root_use: &FixedLockedFile,
        grant: &mut MutationGrant,
    ) -> Result<CommittedLegacyStreamStep, FixedControlError> {
        self.advance_inner(Some(root_use), grant)
    }

    fn advance_inner(
        &mut self,
        root_use: Option<&FixedLockedFile>,
        grant: &mut MutationGrant,
    ) -> Result<CommittedLegacyStreamStep, FixedControlError> {
        let outcome = self.outcome.ok_or(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ))?;
        admit::apply(self, root_use, grant)?;
        self.outcome = None;
        Ok(outcome.committed(self.header))
    }
}
