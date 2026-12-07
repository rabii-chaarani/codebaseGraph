mod payload;
mod proof;

use super::super::{StagingIssue, StagingPayloadCertificate};
use super::PreparedStagingLeaf;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::collection::candidate::LegacyStagingCohortLeaf;
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;

pub(crate) fn prepare_staging_leaf(
    cohort: &LegacyStagingCohortLeaf,
    owner: &LegacySourceOwner,
    root: &RootedDirectory,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedStagingLeaf>, StagingIssue> {
    if cancel() {
        return Err(StagingIssue::Cancelled);
    }
    let floor = memory.reserve(
        std::mem::size_of::<PreparedStagingLeaf>() * 3
            + std::mem::size_of::<StagingPayloadCertificate>() * 3
            + 16384,
    )?;
    let proof = proof::SourceProof::new(cohort, owner);
    proof.check_initial(root, owner, memory)?;
    let file = payload::open_verified(root, &proof.certificate, cancel)?;
    proof.check_current(owner, memory)?;
    if cancel() {
        return Err(StagingIssue::Cancelled);
    }
    MemoryBox::new(proof.into_prepared(file, floor), memory).map_err(StagingIssue::Resource)
}
