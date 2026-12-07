use crate::storage::maintenance::legacy::association::{
    context_digest, LegacyAssociationPreparation, LegacyCheckpoint, LegacyIssue,
};

mod progress;

impl LegacyAssociationPreparation {
    pub(crate) fn checkpoint(&self) -> Result<LegacyCheckpoint, LegacyIssue> {
        if self.pending.is_some() {
            return Err(LegacyIssue::Unknown);
        }
        self.checkpoint_inner(false)
    }
    pub(crate) fn checkpoint_after_cache(&self) -> Result<LegacyCheckpoint, LegacyIssue> {
        if self.pending.is_none() {
            return Err(LegacyIssue::Unknown);
        }
        self.checkpoint_inner(true)
    }
    fn checkpoint_inner(&self, include_pending: bool) -> Result<LegacyCheckpoint, LegacyIssue> {
        let progress = progress::read(self, include_pending)?;
        Ok(LegacyCheckpoint {
            expected: self.expected.clone(),
            database: self.database_stamp,
            manifest: self.manifest_stamp,
            cache_root: self.artifact_root.identity(),
            backup: self.backup,
            repository_identity: self.repository_identity,
            context: context_digest(&self.artifact_root_path, &self.repository),
            files: self.files,
            next: self.cursor.as_ref().map(|c| c.next_offset).unwrap_or(0),
            previous: self.cursor.as_ref().and_then(|c| c.previous),
            count: progress.count,
            chain: progress.chain,
            database_sha256: self.database_sha256,
            manifest_sha256: self.manifest_sha256,
            loader_usable: progress.loader_usable,
            stage: self.stage,
        })
    }
}
