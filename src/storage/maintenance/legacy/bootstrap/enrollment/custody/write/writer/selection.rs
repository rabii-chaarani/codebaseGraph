mod runs;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::bootstrap::checked_entry,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(super) fn verify(
    prepared: &mut PreparedLegacyScope,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let capture = &mut prepared.captured;
    if let Some((path, entry)) = &capture.controls.administration_selector {
        drop(checked_entry(path, *entry, &mut capture.scratch, grant)?);
    }
    if let Some((path, entry)) = &capture.controls.enrollment_runs {
        runs::verify(path, entry.stamp, &mut capture.scratch, grant)?;
    }
    Ok(())
}
