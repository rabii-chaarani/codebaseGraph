use super::identity;
use crate::storage::maintenance::legacy::association::BackupCache;
use sha2::{Digest, Sha256};

pub(super) fn hash_into(hash: &mut Sha256, backup: BackupCache) {
    hash.update(backup.key);
    hash.update(backup.name);
    let mut stamp = [0; 80];
    backup.stamp.encode_checkpoint(&mut stamp);
    hash.update(stamp);
    identity::hash_into(hash, backup.directory);
}
