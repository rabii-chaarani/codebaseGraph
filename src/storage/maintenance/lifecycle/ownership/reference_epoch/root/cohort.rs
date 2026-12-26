use std::fs::File;
use std::path::PathBuf;

use crate::error::NativeError;
use crate::storage::locks::path_identity;

use super::super::super::{ArtifactCohortRecord, ReferenceEpochRecord};

mod file;

pub(super) use file::open;

pub(super) struct Cohort {
    path: PathBuf,
    record: ArtifactCohortRecord,
    _file: File,
}

impl Cohort {
    pub(super) fn matches(
        &self,
        epoch: &ReferenceEpochRecord,
        incarnation: [u8; 32],
    ) -> Result<bool, NativeError> {
        // The descriptor stays alive while we recheck the pathname. A
        // cohort from an earlier incarnation cannot validate an epoch merely
        // because its JSON has the same identity fields.
        Ok(self.record.version == 2
            && self.record.root == epoch.root
            && self.record.coordination == epoch.use_lock
            && self.record.coordination_incarnation == epoch.use_incarnation
            && incarnation == epoch.use_incarnation
            && path_identity(&self.path)? == epoch.cohort)
    }
}
