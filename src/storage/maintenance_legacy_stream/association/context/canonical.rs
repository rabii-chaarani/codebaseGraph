use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::{prepare_canonical, RootOriginBinding};
use crate::storage::maintenance_legacy_stream::association::context::AssociationRequest;

impl AssociationRequest<'_> {
    #[inline(never)]
    pub(in crate::storage::maintenance_legacy_stream::association) fn origin(
        &self,
    ) -> Result<RootOriginBinding, FixedControlError> {
        self.require_running()?;
        let prepared = prepare_canonical(
            self.target,
            self.scope.domain,
            self.scope.expected,
            self.memory,
        )?;
        Ok(prepared.origin_scope())
    }

    pub(in crate::storage::maintenance_legacy_stream::association) fn require_running(
        &self,
    ) -> Result<(), FixedControlError> {
        if (self.cancel)() {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        Ok(())
    }

    pub(in crate::storage::maintenance_legacy_stream::association) fn require_current_owner(
        &self,
    ) -> Result<(), FixedControlError> {
        if let Some(owner) = self.scope.owner {
            if !owner.is_current(self.memory)? {
                return Err(FixedControlError::Invalid(
                    FixedControlProblem::InvalidRecord,
                ));
            }
        }
        Ok(())
    }
}
