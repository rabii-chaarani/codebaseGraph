use super::{is_not_found_error, progress::RecoveryProgress};
use crate::error::NativeError;
use crate::storage::locks::{try_open_existing_locked, LockMode, LockedFile};
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use crate::storage::managed::ManagedStore;
use crate::storage::run_workspace::RunWorkspace;
use std::path::Path;

pub(super) struct ReplayClaim {
    pub(super) lease: LockedFile,
    pub(super) domain: ReferenceDomain,
}

impl ManagedStore {
    pub(super) fn claim_replay(
        &self,
        path: &Path,
        progress: &mut RecoveryProgress<'_>,
    ) -> Result<Option<ReplayClaim>, NativeError> {
        // Replay only borrows existing ownership proof. A run or its lease
        // may already be gone by cooperative retirement.
        let lease = match try_open_existing_locked(&path.join("lease.lock"), LockMode::Exclusive) {
            Ok(Some(lease)) => lease,
            Ok(None) => {
                progress.skipped_lock();
                return Ok(None);
            }
            Err(error) if is_not_found_error(&error) => return Ok(None),
            Err(error) => return Err(error),
        };
        let domain = ReferenceDomain::managed(&self.layout)?;
        if !RunWorkspace::reference_domain(path)?.is_some_and(|actual| actual.same_scope(&domain)) {
            progress.skipped_scope();
            return Ok(None);
        }
        Ok(Some(ReplayClaim { lease, domain }))
    }
}
