use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_generation_gate::receipts::evidence::RemovalEvidence;
use crate::storage::maintenance_generation_gate::retirement::grant::grant_error;
use crate::storage::maintenance_generation_gate::scratch::RemovalScratch;

mod receipts;

pub(super) fn scope(
    managed: FileIdentity,
    root: &RootedDirectory,
    directory: &RootedDirectory,
    evidence: RemovalEvidence<'_>,
    scratch: &RemovalScratch,
    grant: &mut MutationGrant,
) -> Result<(), NativeError> {
    grant.check_time().map_err(grant_error)?;
    let origin_directory = evidence.origin.directory;
    if root.identity() != managed
        || directory.identity() != origin_directory
        || evidence.final_record.directory != origin_directory
        || !scratch.matches_removal(evidence)
    {
        return Err(NativeError::InvalidInput(
            "generation_removal_scope_changed".into(),
        ));
    }
    if scratch.initial_is_idle() {
        receipts::verify(directory, scratch)?;
    }
    Ok(())
}
