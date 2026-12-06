use super::{FileIdentity, PreparedLegacyStagingScope};
use {
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn permission(prepared: &PreparedLegacyStagingScope, generation: u64) -> Record {
    let member = prepared.staging_stamp.identity();
    Record {
        phase: LegacyPhase::Active,
        version: 1,
        member,
        database: None,
        manifest: None,
        cache: member,
        root_use: FileIdentity::from_fixed_words(0, 0),
        confirmation: prepared.binding.digest(),
        job: prepared.job,
        member_name: [0; 128],
        member_len: 0,
        freeze_cache: false,
        operator_generation: generation,
        operator_pending: true,
        pending_source_stamp: Some(prepared.staging_stamp),
        root_default_source: None,
    }
}
