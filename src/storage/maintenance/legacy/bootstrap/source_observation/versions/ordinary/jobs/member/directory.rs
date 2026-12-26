use super::{PreparedLegacyScope, Record};
use {
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
};

pub(super) fn matches(prepared: &PreparedLegacyScope, record: &Record) -> bool {
    let stamp = prepared.captured.entries[3].stamp;
    if let Some(stamp) = stamp {
        if record.member != stamp.identity() {
            return false;
        }
    } else if record.phase != LegacyPhase::Retiring {
        return false;
    }
    let location = &prepared.location;
    location.kind != LegacyScopeKind::ManagedGeneration
        || record.member_name[..record.member_len] == location.member_name[..location.member_len]
}
