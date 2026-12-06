use crate::storage::locks::{
    set_created_file_nonce, FixedControlError, FixedControlProblem as Problem, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::write_range,
    crate::storage::maintenance::legacy::guard::SOURCE_CAPSULE_OFFSET,
};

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
