mod optional;
mod version;

use super::{LegacyConfirmationSource, DIGEST_OFFSET, MAGIC};
use sha2::{Digest, Sha256};

impl LegacyConfirmationSource {
    pub(crate) fn encode_checkpoint(&self, out: &mut [u8; 512]) {
        out.fill(0);
        out[..8].copy_from_slice(MAGIC);
        optional::stamps(out, [self.database, self.manifest]);
        optional::caches(out, self.caches);
        out[208..240].copy_from_slice(&self.pair_binding);
        if let Some(version) = self.version {
            version::write(out, version);
        }
        let digest = Sha256::digest(&out[..DIGEST_OFFSET]);
        out[DIGEST_OFFSET..].copy_from_slice(&digest);
    }
}
