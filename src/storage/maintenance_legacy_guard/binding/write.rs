use super::super::{
    binding::image::BINDING_BYTES,
    wire::{checksum, id},
};
use super::Binding;

impl Binding {
    pub(in crate::storage) fn encode(self) -> [u8; BINDING_BYTES] {
        let mut out = [0; BINDING_BYTES];
        out[..8].copy_from_slice(b"CGLGB001");
        out[8] = self.kind as u8;
        id(&mut out[16..32], self.root);
        id(&mut out[32..48], self.gate);
        id(&mut out[48..64], self.state);
        id(&mut out[64..80], self.owner);
        out[80..112].copy_from_slice(&self.nonce);
        out[112..144].copy_from_slice(&self.owner_nonce);
        out[144..208].copy_from_slice(&self.key);
        out[208..210].copy_from_slice(&(self.database_len as u16).to_le_bytes());
        out[210..212].copy_from_slice(&(self.cache_len as u16).to_le_bytes());
        out[216..472].copy_from_slice(&self.database);
        out[472..728].copy_from_slice(&self.cache);
        id(&mut out[728..744], self.repository);
        checksum(&mut out);
        out
    }
}
