use super::{Custody, Permission, PreparedLegacyStagingScope};
use crate::storage::locks::FileIdentity;
use {
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn initial(
    prepared: &PreparedLegacyStagingScope,
    custody: &Custody,
    permission: &Permission,
    gate: FileIdentity,
) -> Record {
    let staging = custody.roots.staging.identity();
    Record {
        phase: LegacyPhase::Active,
        version: 1,
        member: staging,
        database: None,
        manifest: None,
        cache: staging,
        root_use: gate,
        confirmation: prepared.binding.digest(),
        job: prepared.job,
        member_name: [0; 128],
        member_len: 0,
        freeze_cache: false,
        operator_generation: permission.confirmation.or(permission.cohort).unwrap_or(0),
        operator_pending: true,
        pending_source_stamp: Some(prepared.staging_stamp),
        root_default_source: None,
    }
}
