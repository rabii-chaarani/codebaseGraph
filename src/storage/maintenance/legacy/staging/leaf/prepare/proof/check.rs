use super::super::super::super::StagingIssue;
use super::SourceProof;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;

impl SourceProof {
    pub(in crate::storage::maintenance::legacy::staging::leaf::prepare) fn check_initial(
        &self,
        root: &RootedDirectory,
        owner: &LegacySourceOwner,
        memory: &CleanupMemory,
    ) -> Result<(), StagingIssue> {
        if !self.matches_job(root)
            || !owner
                .is_current(memory)
                .map_err(|_| StagingIssue::Changed)?
        {
            return Err(StagingIssue::Changed);
        }
        Ok(())
    }

    pub(in crate::storage::maintenance::legacy::staging::leaf::prepare) fn check_current(
        &self,
        owner: &LegacySourceOwner,
        memory: &CleanupMemory,
    ) -> Result<(), StagingIssue> {
        if !owner
            .is_current(memory)
            .map_err(|_| StagingIssue::Changed)?
            || !owner.closed_version().same_job_source(&self.current)
        {
            return Err(StagingIssue::Changed);
        }
        Ok(())
    }
}
