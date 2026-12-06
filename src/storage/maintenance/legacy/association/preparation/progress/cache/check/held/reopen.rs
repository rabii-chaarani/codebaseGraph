use super::Cache;
use crate::storage::maintenance::legacy::association::{
    fixed, open_cache, File, LegacyAssociationPreparation, LegacyIssue,
};

impl Cache {
    pub(in super::super) fn reopen(
        self,
        job: &LegacyAssociationPreparation,
        key: [u8; 32],
    ) -> Result<File, LegacyIssue> {
        // DB and manifest are pinned beside this cache. Release it before reopening its name.
        drop(self.file);
        let file = open_cache(&job.artifact_root, key, job.backup)?;
        self.stamp.recheck(&file).map_err(fixed)?;
        Ok(file)
    }
}
