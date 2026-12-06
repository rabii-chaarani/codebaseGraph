use super::super::source_file::stamp;
use super::{
    SourceCreationCapsule, SOURCE_CAPSULE_BYTES, SOURCE_CAPSULE_OFFSET, SOURCE_CAPSULE_STATE_BYTES,
};
use std::fs::File;
use {
    crate::storage::locks::read_fixed_range, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlProblem, crate::storage::locks::RootedDirectory,
};

pub(in crate::storage) fn read_creation_capsule(
    root: &RootedDirectory,
    state: &File,
) -> Result<Option<SourceCreationCapsule>, FixedControlError> {
    let before = stamp(state)?;
    if before.len() != SOURCE_CAPSULE_STATE_BYTES {
        return Ok(None);
    }
    let mut bytes = [0; SOURCE_CAPSULE_BYTES];
    read_fixed_range(state, SOURCE_CAPSULE_OFFSET, &mut bytes)?;
    let capsule = SourceCreationCapsule::decode(&bytes)?;
    if capsule.template.root != root.identity() {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    before.recheck(state)?;
    Ok(Some(capsule))
}
