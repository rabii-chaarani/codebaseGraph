mod replay;

use crate::error::NativeError;
use crate::storage::containment::probe_registry;
use crate::storage::locks::WriterLease;
use crate::storage::managed::{reports::ManagedReconciliation, ManagedStore};
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

impl ManagedStore {
    #[cfg(test)]
    pub(in crate::storage::managed) fn recover_required_with_owned_writer(
        &self,
        writer: &WriterLease,
    ) -> Result<ManagedReconciliation, NativeError> {
        self.recover_required_with_owned_writer_policy(writer, false)
    }

    #[cfg(test)]
    pub(in crate::storage::managed) fn recover_required_for_read_with_owned_writer(
        &self,
        writer: &WriterLease,
    ) -> Result<ManagedReconciliation, NativeError> {
        self.recover_required_with_owned_writer_policy(writer, true)
    }

    pub(in crate::storage::managed) fn recover_refresh_base(
        &self,
        writer: &WriterLease,
        defer_if_state_busy: bool,
    ) -> Result<(), NativeError> {
        let result = self.recover_required_with_owned_writer_policy(writer, defer_if_state_busy)?;
        if result.required_replay_complete {
            return Ok(());
        }
        if let Some(issue) = result.janitor.first_issue {
            return Err(NativeError::InvalidInput(format!(
                "managed refresh base unavailable: {}: {}",
                issue.stage.reason(),
                issue.source
            )));
        }
        let reason = result
            .janitor
            .deferred_reason
            .unwrap_or("managed_recovery_incomplete");
        Err(NativeError::InvalidInput(format!(
            "managed refresh base unavailable: {reason}"
        )))
    }

    fn recover_required_with_owned_writer_policy(
        &self,
        _writer: &WriterLease,
        defer_if_state_busy: bool,
    ) -> Result<ManagedReconciliation, NativeError> {
        if !self.has_existing_run_work()? {
            return Ok(Self::deferred_required_report(
                "managed_janitor_deferred",
                false,
                true,
            ));
        }
        if !matches!(
            probe_registry(&self.layout.phase_workspace_root()),
            Ok(true)
        ) {
            return Ok(Self::blocked_recovery("managed_containment_unresolved"));
        }
        let domain = ReferenceDomain::managed(&self.layout)?;
        let Ok(Some(mutation)) = ReferenceMutation::try_begin_in_domain(&domain) else {
            return Ok(Self::blocked_recovery(
                "managed_reference_control_unavailable",
            ));
        };
        self.replay_required_runs(&mutation, defer_if_state_busy)
    }
}
