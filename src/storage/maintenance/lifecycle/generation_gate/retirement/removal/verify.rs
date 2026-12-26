use crate::{
    error::NativeError,
    storage::{
        locks::{FileIdentity, RootedDirectory},
        maintenance::{
            collection::budget::MutationGrant,
            lifecycle::generation_gate::{retirement::grant::grant_error, scratch::RemovalScratch},
        },
    },
};

mod receipts;

pub(super) fn scope(
    managed: FileIdentity,
    root: &RootedDirectory,
    directory: &RootedDirectory,
    closed_directory: (FileIdentity, FileIdentity),
    scratch: &RemovalScratch,
    grant: &mut MutationGrant,
    matches_proof: impl FnOnce() -> bool,
) -> Result<(), NativeError> {
    grant.check_time().map_err(grant_error)?;
    let (origin_directory, final_directory) = closed_directory;
    if root.identity() != managed
        || directory.identity() != origin_directory
        || final_directory != origin_directory
        || !matches_proof()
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
