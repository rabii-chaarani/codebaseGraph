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
    pub(in crate::storage::managed) fn recover_required_with_owned_writer(
        &self,
        writer: &WriterLease,
    ) -> Result<ManagedReconciliation, NativeError> {
        self.recover_required_with_owned_writer_policy(writer, false)
    }

    pub(in crate::storage::managed) fn recover_required_for_read_with_owned_writer(
        &self,
        writer: &WriterLease,
    ) -> Result<ManagedReconciliation, NativeError> {
        self.recover_required_with_owned_writer_policy(writer, true)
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
