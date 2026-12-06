use super::{FileIdentity, PreparedLegacyStagingScope};
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
};

pub(super) fn template(prepared: &PreparedLegacyStagingScope, root: FileIdentity) -> Binding {
    let zero = FileIdentity::from_fixed_words(0, 0);
    let mut cache = [0; 256];
    cache[..14].copy_from_slice(b"native-staging");
    Binding {
        kind: LegacyScopeKind::NativeStaging,
        root,
        gate: zero,
        state: zero,
        owner: zero,
        nonce: prepared.job,
        owner_nonce: [0; 32],
        key: [0; 64],
        database: [0; 256],
        database_len: 0,
        cache,
        cache_len: 14,
        repository: prepared.repository,
    }
}
