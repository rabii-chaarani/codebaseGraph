use super::{FileIdentity, PreparedLegacyScope};
use crate::storage::maintenance::legacy::guard::Binding;
use std::path::Path;

pub(super) fn template(prepared: &PreparedLegacyScope, root: FileIdentity) -> Binding {
    let location = &prepared.location;
    let (database, database_len) = filename(&location.database);
    let (cache, cache_len) = filename(&location.artifact);
    let zero = FileIdentity::from_fixed_words(0, 0);
    Binding {
        kind: location.kind,
        root,
        gate: zero,
        state: zero,
        owner: zero,
        nonce: prepared.captured.job,
        owner_nonce: [0; 32],
        key: location.key,
        database,
        database_len,
        cache,
        cache_len,
        repository: prepared.captured.entries[1].stamp.unwrap().identity(),
    }
}

fn filename(path: &Path) -> ([u8; 256], usize) {
    let name = path.file_name().unwrap().as_encoded_bytes();
    let mut bytes = [0; 256];
    bytes[..name.len()].copy_from_slice(name);
    (bytes, name.len())
}
