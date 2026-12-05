use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_legacy_guard::{invalid, LegacyPhase};

pub(super) fn needs_publication(
    phase: LegacyPhase,
    cohort: bool,
) -> Result<bool, FixedControlError> {
    match phase {
        LegacyPhase::Active => Ok(true),
        LegacyPhase::Removed if cohort => Ok(true),
        LegacyPhase::Preparing | LegacyPhase::Retiring => Ok(false),
        _ => Err(invalid(Problem::Busy)),
    }
}
