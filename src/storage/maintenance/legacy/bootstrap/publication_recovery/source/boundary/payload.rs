mod existing;

use crate::storage::locks::{FixedControlError, FixedControlScratch, FixedLockedFile};
use crate::storage::maintenance::legacy::bootstrap::scope_layout::paths::Paths;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

pub(super) fn lock(
    paths: &Paths,
    phase: LegacyPhase,
    scratch: &mut FixedControlScratch,
) -> Result<[Option<FixedLockedFile>; 3], FixedControlError> {
    // Recovery may verify existing use locks and cannot create a missing namespace.
    let mut held = [None, None, None];
    for (slot, path) in held
        .iter_mut()
        .zip([&paths.family, &paths.native, &paths.root_use])
    {
        *slot = existing::open(path, phase == LegacyPhase::Removed, scratch)?;
    }
    Ok(held)
}
