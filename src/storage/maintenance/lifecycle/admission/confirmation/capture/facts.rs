use super::super::super::Entry;
use super::super::{LegacyConfirmationSource, LegacyConfirmationVersion};

pub(super) fn legacy_confirmation_facts(
    entries: &[Entry; 5],
    version: Option<LegacyConfirmationVersion>,
) -> LegacyConfirmationSource {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"CGDEFAULTSOURCE01");
    for entry in entries {
        let path = entry.path.as_os_str().as_encoded_bytes();
        hash.update((path.len() as u64).to_le_bytes());
        hash.update(path);
    }
    LegacyConfirmationSource {
        database: entries[0].stamp,
        manifest: entries[1].stamp,
        caches: [
            entries[2].stamp.map(|s| s.identity()),
            entries[3].stamp.map(|s| s.identity()),
        ],
        version,
        pair_binding: hash.finalize().into(),
    }
}
