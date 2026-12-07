mod snapshot;

use super::super::observation::Observation;
use super::{build::prepare_pending_source_recovery, PreparedSourceRecovery};
use std::fs::File;
use {crate::storage::locks::FixedControlError, crate::storage::locks::RootedDirectory};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

pub(in crate::storage) fn prepare_source_observation(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
    owner: &File,
    memory: &CleanupMemory,
) -> Result<(Observation, Option<MemoryBox<PreparedSourceRecovery>>), FixedControlError> {
    let data =
        prepare_source_observation_with_owner_boxed(root, gate, state, owner_name, owner, memory)?
            .into_inner();
    Ok((data.observed.into_inner(), data.recovery))
}
#[inline(never)]
pub(in crate::storage) fn prepare_source_observation_boxed(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedSourceObservationData>, FixedControlError> {
    let owner = root.open_readonly_file(owner_name)?;
    prepare_source_observation_with_owner_boxed(root, gate, state, owner_name, &owner, memory)
}
pub(in crate::storage) fn prepare_source_observation_with_owner_boxed(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
    owner: &File,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedSourceObservationData>, FixedControlError> {
    let floor = memory
        .reserve(std::mem::size_of::<PreparedSourceRecovery>() * 2 + 16384)
        .map_err(FixedControlError::Resource)?;
    let observed = snapshot::source_snapshot_boxed(root, gate, state, owner_name, owner, memory)?;
    let recovery = if observed.pending {
        Some(prepare_pending_source_recovery(
            gate, state, owner, &observed, floor, memory,
        )?)
    } else {
        None
    };
    MemoryBox::new(PreparedSourceObservationData { observed, recovery }, memory)
        .map_err(FixedControlError::Resource)
}

/// Large observation and recovery images remain heap-backed and budgeted.
pub(in crate::storage) struct PreparedSourceObservationData {
    pub(in crate::storage) observed: MemoryBox<Observation>,
    pub(in crate::storage) recovery: Option<MemoryBox<PreparedSourceRecovery>>,
}
