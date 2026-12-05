use super::{Images, COMMIT_BYTES, SELECTOR_BYTES, SLOT_BYTES};

impl Images {
    pub(in crate::storage::maintenance_legacy_guard) fn empty() -> Self {
        Self {
            slots: [[0; SLOT_BYTES]; 2],
            selector: [0; SELECTOR_BYTES],
        }
    }

    pub(in crate::storage::maintenance_legacy_guard) fn slot_bytes(
        &self,
        index: usize,
    ) -> &[u8; SLOT_BYTES] {
        &self.slots[index]
    }

    pub(in crate::storage::maintenance_legacy_guard) fn intent_bytes(&self) -> &[u8] {
        &self.selector[COMMIT_BYTES..]
    }

    pub(in crate::storage::maintenance_legacy_guard) fn intended_slot(&self) -> &[u8] {
        &self.intent_bytes()[96..96 + SLOT_BYTES]
    }
}
