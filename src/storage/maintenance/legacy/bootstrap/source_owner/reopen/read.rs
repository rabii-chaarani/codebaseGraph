use super::open::OpenOwner;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::path::Path;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::prepare_source_observation,
    crate::storage::maintenance::legacy::guard::Observation,
};

pub(super) fn observation(
    opened: &OpenOwner,
    owner_path: &Path,
    memory: &CleanupMemory,
) -> Result<Observation, FixedControlError> {
    let name = owner_path
        .file_name()
        .map(|n| n.as_encoded_bytes())
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    let (observed, _) = prepare_source_observation(
        &opened.root,
        opened.gate.file(),
        &opened.state,
        name,
        opened.owner.file(),
        memory,
    )?;
    Ok(observed)
}
