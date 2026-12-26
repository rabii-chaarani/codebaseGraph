mod controls;

use super::{coverage::Coverage, retained_binding, root::ObservedRoot, AcceptedLegacyRootCohort};
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox, MemoryReservation},
        lifecycle::admission::PreparedTargetBinding,
    },
};

pub(super) fn boxed(
    root: ObservedRoot,
    coverage: Coverage,
    binding: &PreparedTargetBinding,
    floor: MemoryReservation,
    memory: &CleanupMemory,
) -> Result<MemoryBox<AcceptedLegacyRootCohort>, FixedControlError> {
    let target_binding = retained_binding(binding, memory)?;
    let operator_generation = root.control.record.operator_generation;
    let default_source = root.control.record.root_default_source;
    let scope = coverage.scope;
    let controls = controls::capture(root)?;
    let receipts = coverage.pin()?;
    let proof = AcceptedLegacyRootCohort {
        target_binding,
        operator_generation,
        scope,
        default_source,
        controls,
        receipts,
        _floor: floor,
    };
    MemoryBox::new(proof, memory).map_err(FixedControlError::Resource)
}
