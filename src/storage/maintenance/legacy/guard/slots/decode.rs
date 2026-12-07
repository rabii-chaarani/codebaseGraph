use super::{Facts, Images};
use {
    crate::storage::maintenance::lifecycle::controls::decode_commit,
    crate::storage::maintenance::lifecycle::controls::decode_intent,
    crate::storage::maintenance::lifecycle::controls::decode_slot,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
};

impl Images {
    pub(in crate::storage::maintenance::legacy::guard) fn decode(&self, nonce: &[u8; 32]) -> Facts {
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
