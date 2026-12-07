mod member;

use super::{FileIdentity, FixedControlError, PreparedLegacyScope, Request};
use crate::storage::maintenance::legacy::bootstrap::source_preparation::confirmation::digest;
use {
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn permission(
    prepared: &PreparedLegacyScope,
    request: &Request,
) -> Result<Record, FixedControlError> {
    let location = &prepared.location;
    let captured = &prepared.captured;
    let entries = &captured.entries;
    let freeze_cache = prepared.freeze_cache && location.kind == LegacyScopeKind::DefaultDirect;
    Ok(Record {
        phase: LegacyPhase::Active,
        version: 1,
        member: member::identity(entries)?,
        database: entries[4].stamp,
        manifest: entries[5].stamp,
        cache: entries[2].stamp.unwrap().identity(),
        root_use: FileIdentity::from_fixed_words(0, 0),
        confirmation: digest(prepared),
        job: captured.job,
        member_name: location.member_name,
        member_len: location.member_len,
        freeze_cache,
        operator_generation: request.generation,
        operator_pending: true,
        pending_source_stamp: entries[2].stamp,
        root_default_source: member::confirmation_source(location.kind, request.source),
    })
}
