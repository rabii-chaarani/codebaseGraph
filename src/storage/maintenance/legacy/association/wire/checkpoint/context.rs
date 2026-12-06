use super::LegacyCheckpoint;
use sha2::{Digest, Sha256};
use std::path::Path;

mod backup;
mod identity;

pub(in crate::storage::maintenance::legacy::association) fn context_digest(
    root: &Path,
    repository: &Path,
) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"CGLegacyContext01");
    hash.update((root.as_os_str().as_encoded_bytes().len() as u64).to_le_bytes());
    hash.update(root.as_os_str().as_encoded_bytes());
    hash.update(repository.as_os_str().as_encoded_bytes());
    hash.finalize().into()
}

impl LegacyCheckpoint {
    pub(crate) fn context_digest(&self) -> [u8; 32] {
        let mut epoch = [0; 512];
        self.expected.encode_checkpoint(&mut epoch);
        let mut db = [0; 80];
        self.database.encode_checkpoint(&mut db);
        let mut manifest = [0; 80];
        self.manifest.encode_checkpoint(&mut manifest);
        let mut hash = Sha256::new();
        hash.update(b"CGLegacyJobContext01");
        hash.update(epoch);
        hash.update(db);
        hash.update(manifest);
        identity::hash_into(&mut hash, self.cache_root);
        hash.update(self.context);
        identity::hash_into(&mut hash, self.repository_identity);
        if let Some(backup) = self.backup {
            backup::hash_into(&mut hash, backup);
        }
        hash.finalize().into()
    }
}
