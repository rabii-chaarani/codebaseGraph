mod capsule;

use super::controls::Controls;
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        legacy::guard::{prepare_source_observation_boxed, Binding, Record},
    },
};

pub(in crate::storage::maintenance::legacy::bootstrap::source_observation) type Accepted =
    (Binding, Record);

pub(super) fn facts(
    controls: &Controls<'_>,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<Accepted>>, FixedControlError> {
    let observed = prepare_source_observation_boxed(
        &controls.root,
        controls.gate.file(),
        &controls.state,
        controls.owner_name,
        memory,
    );
    match observed {
        Ok(data) => boxed((data.observed.binding, data.observed.record), memory),
        Err(error) => capsule::recover(controls, error, memory),
    }
}

fn boxed(
    facts: Accepted,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<Accepted>>, FixedControlError> {
    MemoryBox::new(facts, memory)
        .map(Some)
        .map_err(FixedControlError::Resource)
}
