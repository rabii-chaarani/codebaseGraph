use crate::error::NativeError;
use crate::storage::locks::LockMode;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use crate::storage::managed::{
    recovery::RecoveryMode, reports::ManagedReconciliation, ManagedStore,
};

impl ManagedStore {
    pub(super) fn replay_required_runs(
        &self,
        mutation: &ReferenceMutation<'_>,
    ) -> Result<ManagedReconciliation, NativeError> {
        let mut result = Self::deferred_required_report("managed_janitor_deferred", true, true);
        let _state = self.open_state_lock(LockMode::Exclusive)?;
        let mut active = self.read_active_generation()?;
        self.recover_runs_locked_typed(
            &mut active,
            &mut result.janitor,
            &mut result.recovery,
            RecoveryMode::Required,
            mutation,
        )?;
        Ok(ManagedReconciliation::new(result.recovery, result.janitor))
    }
}
