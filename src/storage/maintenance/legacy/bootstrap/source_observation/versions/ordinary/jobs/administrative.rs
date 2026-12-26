use super::PreparedLegacyScope;
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn matches(prepared: &PreparedLegacyScope, binding: &Binding, record: &Record) -> bool {
    let captured = &prepared.captured;
    binding.kind == prepared.location.kind
        && binding.root == captured.entries[0].stamp.unwrap().identity()
        && record.cache == captured.entries[2].stamp.unwrap().identity()
        && record.confirmation == captured.controls.cohort_scope
        && matches!(record.phase, LegacyPhase::Preparing | LegacyPhase::Active)
}
