mod proof;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::scope_layout::captures::Captured;

pub(super) fn verify(
    capture: &mut Captured,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    for (path, entry) in &capture.controls.confirmation_caches {
        grant.take_entry()?;
        proof::compare(path, entry.stamp, &mut capture.scratch)?;
    }
    Ok(())
}
