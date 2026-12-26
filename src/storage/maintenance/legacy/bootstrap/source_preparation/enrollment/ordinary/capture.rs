mod uses;

use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;
use {
    crate::storage::maintenance::legacy::bootstrap::scope_layout::runs::prepare_empty_runs,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
    crate::storage::maintenance::legacy::bootstrap::PreparedSourceObservation,
};

pub(super) fn refresh(
    prepared: &mut PreparedLegacyScope,
    memory: &CleanupMemory,
) -> Result<RootedDirectory, FixedControlError> {
    let location = &prepared.location;
    if location.kind == LegacyScopeKind::ManagedGeneration {
        prepared.captured.controls.enrollment_runs =
            Some(prepare_empty_runs(&location.root, memory)?);
    }
    prepared.observation =
        PreparedSourceObservation::read(&location.root, &prepared.paths.controls, None, memory)?;
    uses::refresh(prepared)?;
    let identity = prepared.captured.entries[0].stamp.unwrap().identity();
    RootedDirectory::open_readonly_root(&prepared.location.root, identity)
        .map_err(FixedControlError::from)
}
