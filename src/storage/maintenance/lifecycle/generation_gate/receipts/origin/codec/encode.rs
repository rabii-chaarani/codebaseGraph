#[cfg(test)]
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::encode::id_put;
use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::write::write as seal_write;
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaves,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::model::Origin,
};

mod identities;

impl Origin {
    pub(crate) fn encode(self) -> [u8; ORIGIN_BYTES] {
        let mut b = [0; ORIGIN_BYTES];
        b[..8].copy_from_slice(b"CGGEN001");
        b[8..16].copy_from_slice(&2u64.to_le_bytes());
        b[16] = self.generation_len;
        b[32..160].copy_from_slice(&self.generation);
        identities::write(&mut b, &self);
        b[224..256].copy_from_slice(&self.scope.incarnation);
        b[320..352].copy_from_slice(&self.operation);
        leaves::encode(&mut b, &self.leaves);
        id_put(&mut b[1744..1760], self.manifest_resource);
        if let Some(id) = self.native_lock {
            b[1760] = 1;
            id_put(&mut b[1768..1784], id);
        }
        seal_write(&mut b);
        b
    }
}

impl Origin {
    #[cfg(test)]
    pub(crate) fn checked_image(self) -> Result<[u8; ORIGIN_BYTES], NativeError> {
        let bytes = self.encode();
        if Self::decode(&bytes).is_none() {
            return Err(NativeError::InvalidInput(
                "generation_bundle_incomplete".into(),
            ));
        }
        Ok(bytes)
    }
}
