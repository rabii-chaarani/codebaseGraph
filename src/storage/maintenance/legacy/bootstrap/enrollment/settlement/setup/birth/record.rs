use super::{Permission, PreparedLegacyScope};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::legacy::bootstrap::enrollment::settlement::request;
use {
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn initial(
    prepared: &PreparedLegacyScope,
    (artifact, member): (FileIdentity, FileIdentity),
    permission: &Permission<'_>,
) -> Record {
    let location = &prepared.location;
    let capture = &prepared.captured;
    let confirmation = permission.confirmation.as_ref();
    let cohort = permission.cohort.as_ref();
    let entries = &capture.entries;
    let root_use = entries[9].stamp.map(|stamp| stamp.identity());
    Record {
        phase: LegacyPhase::Active,
        version: 1,
        member,
        database: entries[4].stamp,
        manifest: entries[5].stamp,
        cache: artifact,
        root_use: root_use.unwrap_or(FileIdentity::from_fixed_words(0, 0)),
        confirmation: request::digest(prepared),
        job: capture.job,
        member_name: location.member_name,
        member_len: location.member_len,
        freeze_cache: prepared.freeze_cache && location.kind == LegacyScopeKind::DefaultDirect,
        operator_generation: request::generation(confirmation, cohort),
        operator_pending: true,
        pending_source_stamp: entries[2].stamp,
        root_default_source: request::source(location.kind, confirmation, cohort),
    }
}
