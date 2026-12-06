mod decode;

use crate::storage::maintenance::legacy::stream::source::active::ActiveSourceSnapshot;
use sha2::{Digest, Sha256};
use {
    crate::storage::maintenance::legacy::stream::protocol::wire::checksum::finish,
    crate::storage::maintenance::legacy::stream::protocol::wire::integer::put,
};

impl ActiveSourceSnapshot {
    pub(in crate::storage::maintenance::legacy::stream::source) fn encode(
        &self,
        out: &mut [u8; 512],
    ) {
        out.fill(0);
        out[..8].copy_from_slice(b"CGLGAS01");
        self.database
            .encode_checkpoint((&mut out[16..96]).try_into().unwrap());
        self.manifest
            .encode_checkpoint((&mut out[96..176]).try_into().unwrap());
        let (a, b) = self.cache.fixed_words();
        put(&mut out[176..], a);
        put(&mut out[184..], b);
        out[192..224].copy_from_slice(&self.epoch);
        finish(out);
    }
    pub(crate) fn context_digest(&self) -> [u8; 32] {
        let mut image = [0; 512];
        self.encode(&mut image);
        Sha256::digest(image).into()
    }
}
