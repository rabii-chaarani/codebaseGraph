mod observe;
mod required;
mod runs;

use super::{
    reports::{ManagedJanitorReport, ManagedReconciliation, ManagedRecoveryReport},
    ManagedStore,
};
#[cfg(test)]
use crate::error::NativeError;
#[cfg(test)]
use crate::storage::locks::{try_open_locked, LockMode};

#[derive(Clone, Copy)]
pub(super) enum RecoveryMode {
    Required,
    #[cfg(test)]
    Cleanup,
}

impl ManagedStore {
    fn deferred_required_report(
        reason: &'static str,
        pending: bool,
        recovery_complete: bool,
    ) -> ManagedReconciliation {
        ManagedReconciliation::new(
            ManagedRecoveryReport {
                observation_complete: recovery_complete,
                ..ManagedRecoveryReport::default()
            },
            ManagedJanitorReport {
                deferred_reason: Some(reason),
                pending,
                ..ManagedJanitorReport::default()
            },
        )
    }
    fn blocked_recovery(reason: &'static str) -> ManagedReconciliation {
        Self::deferred_required_report(reason, true, false)
    }

    #[cfg(test)]
    pub(crate) fn recover_for_read(&self) -> Result<ManagedReconciliation, NativeError> {
        if !self.has_existing_run_work()? {
            return Ok(Self::deferred_required_report(
                "managed_janitor_deferred",
                false,
                true,
            ));
        }
        let Some(writer) = try_open_locked(self.layout.writer_lock_path(), LockMode::Exclusive)?
        else {
            return Ok(Self::blocked_recovery("managed_writer_busy"));
        };
        self.recover_required_for_read_with_owned_writer(&writer)
    }
}
