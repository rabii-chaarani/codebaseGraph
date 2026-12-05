use super::super::super::maintenance_controls::{
    decode_commit, decode_intent, decode_slot, COMMIT_BYTES,
};
use super::{Facts, Images};

impl Images {
    pub(in crate::storage::maintenance_legacy_guard) fn decode(&self, nonce: &[u8; 32]) -> Facts {
        Facts {
            slots: self
                .slots
                .each_ref()
                .map(|bytes| decode_slot(bytes, nonce).ok()),
            commit: decode_commit(&self.selector[..COMMIT_BYTES], nonce).ok(),
            intent: decode_intent(self.intent_bytes(), nonce).ok(),
        }
    }
}
