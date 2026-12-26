use super::super::{directories, memory};
use super::{initial, stamps, Inputs};
use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyIssue,
};

pub(in super::super) fn prepare(
    input: Inputs<'_>,
    memory: &CleanupMemory,
) -> Result<LegacyAssociationPreparation, LegacyIssue> {
    let floor = memory::reserve(input.repository_root, input.artifact_root_path, memory)?;
    let directories = directories::bind(
        input.repository_root,
        input.artifact_root_path,
        &input.artifact_root,
        memory,
    )?;
    let stamps = stamps::capture(&input.database, &input.manifest)?;
    Ok(initial::job(
        input,
        (directories.repository_identity, stamps, floor),
    ))
}
