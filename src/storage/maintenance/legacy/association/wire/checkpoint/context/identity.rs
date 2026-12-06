use crate::storage::locks::FileIdentity;
use sha2::{Digest, Sha256};

pub(super) fn hash_into(hash: &mut Sha256, identity: FileIdentity) {
    let (first, second) = identity.fixed_words();
    hash.update(first.to_le_bytes());
    hash.update(second.to_le_bytes());
}
