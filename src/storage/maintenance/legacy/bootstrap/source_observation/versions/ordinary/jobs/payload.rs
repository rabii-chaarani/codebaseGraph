use super::PreparedLegacyScope;
use {
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn matches(prepared: &PreparedLegacyScope, record: &Record) -> bool {
    let entries = &prepared.captured.entries;
    let same = record.database == entries[4].stamp && record.manifest == entries[5].stamp;
    match record.phase {
        LegacyPhase::Preparing => same,
        LegacyPhase::Retiring => true,
        LegacyPhase::Active => {
            same && record.operator_pending
                && record.confirmation == prepared.binding.digest()
                && record.pending_source_stamp == entries[2].stamp
        }
        LegacyPhase::Removed => false,
    }
}
