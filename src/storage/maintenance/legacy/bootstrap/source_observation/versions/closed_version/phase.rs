use super::{LegacyClosedVersion, LegacyPhase};

pub(in crate::storage::maintenance::legacy::bootstrap::source_observation) fn is_closed(
    phase: LegacyPhase,
) -> bool {
    matches!(
        phase,
        LegacyPhase::Preparing | LegacyPhase::Retiring | LegacyPhase::Removed
    )
}

pub(super) fn follows(version: &LegacyClosedVersion, original: &LegacyClosedVersion) -> bool {
    use LegacyPhase::{Preparing, Removed, Retiring};
    let steps = match (original.phase, version.phase) {
        (phase, current) if phase == current => 0,
        (Preparing, Retiring) | (Retiring, Removed) => 1,
        (Preparing, Removed) => 2,
        _ => return false,
    };
    original.version.checked_add(steps) == Some(version.version)
}
