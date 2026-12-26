use crate::storage::locks::{FixedControlError, FixedControlKind as Kind};
use {
    crate::storage::maintenance::legacy::bootstrap::entry::capture,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(super) fn refresh(prepared: &mut PreparedLegacyScope) -> Result<(), FixedControlError> {
    let paths = &prepared.paths;
    let capture_targets = [
        (6, &prepared.location.writer),
        (7, &paths.family),
        (8, &paths.native),
        (9, &paths.root_use),
    ];
    let captured = &mut prepared.captured;
    for (index, path) in capture_targets {
        captured.entries[index] = capture(path, Kind::File, true, &mut captured.scratch)?;
    }
    Ok(())
}
