use super::Witnesses;

mod certificate;
mod native;
use crate::storage::maintenance::legacy::association::{
    CleanupMemory, ValidationIssue, WitnessEvent, WitnessKey,
};

pub(super) fn replay(
    held: &Witnesses<'_>,
    memory: &CleanupMemory,
    emit: &mut dyn FnMut(WitnessEvent<WitnessKey>) -> Result<(), ValidationIssue>,
) -> Result<(), ValidationIssue> {
    let _floor = memory.reserve(std::mem::size_of::<Witnesses<'_>>() + 16384)?;
    require_sources(held)?;
    native::replay(held, memory, emit)?;
    certificate::replay(held, memory, emit)?;
    require_sources(held)
}

fn require_sources(held: &Witnesses<'_>) -> Result<(), ValidationIssue> {
    held.db_stamp
        .recheck(held.database)
        .map_err(|_| ValidationIssue::Schema)?;
    held.manifest_stamp
        .recheck(held.manifest)
        .map_err(|_| ValidationIssue::Schema)
}
