use crate::storage::locks::{
    set_created_file_nonce, FixedControlError, FixedControlProblem as Problem, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::guard::{invalid, write_range, SOURCE_CAPSULE_OFFSET};
use std::fs::File;

pub(super) fn publish(
    root: &RootedDirectory,
    state: &File,
    job: &[u8; 32],
    image: &[u8],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if state.metadata()?.len() != 0 {
        return Err(invalid(Problem::Changed));
    }
    grant.take_entry()?;
    set_created_file_nonce(state, job)?;
    write_range(state, SOURCE_CAPSULE_OFFSET, image, grant)?;
    grant.take_entry()?;
    root.sync_namespace()?;
    Ok(())
}
