use super::StateImage;
use crate::storage::maintenance::legacy::guard::BINDING_BYTES;
use sha2::{Digest, Sha256};

pub(super) fn committed(job: &[u8; 32], image: &StateImage) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"CGLegacySourceBirthCommitted01");
    hash.update(job);
    hash.update(&image[..BINDING_BYTES]);
    hash.finalize().into()
}
