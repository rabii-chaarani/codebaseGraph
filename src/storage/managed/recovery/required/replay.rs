use crate::error::NativeError;
use crate::storage::locks::try_open_locked;
use crate::storage::locks::LockMode;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use crate::storage::managed::{
    recovery::RecoveryMode, reports::ManagedReconciliation, ManagedStore,
};

impl ManagedStore {
    pub(super) fn replay_required_runs(
        &self,
        mutation: &ReferenceMutation<'_>,
        defer_if_state_busy: bool,
    ) -> Result<ManagedReconciliation, NativeError> {
        let mut result = Self::deferred_required_report("managed_janitor_deferred", true, true);
        let _state = if defer_if_state_busy {
            let Some(state) = try_open_locked(self.layout.state_lock_path(), LockMode::Exclusive)?
            else {
                return Ok(Self::blocked_recovery("managed_state_busy"));
            };
            state
        } else {
            self.open_state_lock(LockMode::Exclusive)?
        };
        let mut active = self.read_active_generation()?;
        let complete = self.recover_runs_locked_typed(
            &mut active,
            &mut result.janitor,
            &mut result.recovery,
            RecoveryMode::Required,
            mutation,
        )?;
        let mut report = ManagedReconciliation::new(result.recovery, result.janitor);
        report.required_replay_complete = complete;
        Ok(report)
    }
}
