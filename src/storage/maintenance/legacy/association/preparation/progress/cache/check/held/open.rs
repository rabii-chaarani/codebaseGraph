use super::Cache;
use crate::storage::maintenance::legacy::association::{
    fixed, open_cache, FixedControlKind, FixedFileStamp, LegacyAssociationPreparation, LegacyIssue,
};

impl Cache {
    pub(in super::super) fn open(
        job: &LegacyAssociationPreparation,
        key: [u8; 32],
    ) -> Result<Self, LegacyIssue> {
        let file = open_cache(&job.artifact_root, key, job.backup)?;
        let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).map_err(fixed)?;
        Ok(Self { file, stamp })
    }
}
