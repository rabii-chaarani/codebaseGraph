use super::{known_payload_count, Association, ReplayStagingCertificates, StagingIssue};
use crate::storage::locks::{path_identity, FileIdentity};

impl<R: ReplayStagingCertificates + ?Sized> Association<'_, R> {
    pub(in crate::storage::maintenance::legacy::staging::association::prepare::check) fn recheck(
        &self,
        known: u64,
        repository: FileIdentity,
    ) -> Result<(), StagingIssue> {
        if known_payload_count(self.root, self.cancel)? != known
            || path_identity(self.repository_root).map_err(|_| StagingIssue::Changed)? != repository
        {
            return Err(StagingIssue::Changed);
        }
        (self.source_check)()?;
        if (self.cancel)() {
            return Err(StagingIssue::Cancelled);
        }
        Ok(())
    }
}
