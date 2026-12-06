use crate::storage::locks::{FileIdentity, LockedFile};
use std::path::PathBuf;

use super::ArtifactUseLease;

impl ArtifactUseLease {
    pub(super) fn without_activity(
        root: PathBuf,
        identity: FileIdentity,
        lock: LockedFile,
    ) -> Self {
        Self {
            root,
            identity,
            lock,
            reference_activity: None,
            legacy_source: None,
        }
    }

    pub(crate) fn into_lock(self) -> LockedFile {
        let mut lock = self.lock;
        if let Some(activity) = self.reference_activity.and_then(|activity| activity.guard) {
            lock.retain(activity);
        }
        lock
    }
}
