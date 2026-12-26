use super::{Custody, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlKind as Kind, FixedFileStamp};
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
};

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) fn current(
    prepared: &PreparedLegacyStagingScope,
    custody: &Custody,
) -> Result<Binding, FixedControlError> {
    let mut cache = [0; 256];
    cache[..14].copy_from_slice(b"native-staging");
    Ok(Binding {
        kind: LegacyScopeKind::NativeStaging,
        root: custody.roots.root.identity(),
        gate: FixedFileStamp::capture(custody.gate.file(), Kind::File)?.identity(),
        state: FixedFileStamp::capture(&custody.state, Kind::File)?.identity(),
        owner: FixedFileStamp::capture(custody.owner.file(), Kind::File)?.identity(),
        nonce: prepared.nonce,
        owner_nonce: prepared.owner_nonce,
        key: [0; 64],
        database: [0; 256],
        database_len: 0,
        cache,
        cache_len: 14,
        repository: prepared.repository,
    })
}
