use super::LegacyClosedVersion;
use crate::storage::maintenance::legacy::guard::id;
use sha2::{Digest, Sha256};

impl LegacyClosedVersion {
    pub(crate) fn context_digest(&self) -> [u8; 32] {
        let mut bytes = [0; 320];
        id(&mut bytes[0..16], self.root);
        id(&mut bytes[16..32], self.state);
        id(&mut bytes[32..48], self.gate);
        bytes[48..80].copy_from_slice(&self.nonce);
        bytes[80..88].copy_from_slice(&self.version.to_le_bytes());
        bytes[88..120].copy_from_slice(&self.job);
        bytes[120] = self.phase as u8;
        id(&mut bytes[128..144], self.member);
        if let Some(stamp) = self.database {
            stamp.encode_checkpoint((&mut bytes[144..224]).try_into().unwrap());
        }
        if let Some(stamp) = self.manifest {
            stamp.encode_checkpoint((&mut bytes[224..304]).try_into().unwrap());
        }
        id(&mut bytes[304..320], self.cache);
        Sha256::digest(bytes).into()
    }
}
