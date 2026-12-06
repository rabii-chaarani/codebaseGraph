use super::super::super::{COMMIT_BYTES, INTENT_BYTES, SELECTOR_BYTES, SLOT_BYTES};

/// Fixed images for one primary publication and its durable readback.
pub(crate) struct PrimaryPublicationScratch {
    pub(super) slot: [u8; SLOT_BYTES],
    pub(super) intent: [u8; INTENT_BYTES],
    pub(super) commit: [u8; COMMIT_BYTES],
    pub(super) readback: [u8; SELECTOR_BYTES],
}

impl PrimaryPublicationScratch {
    pub(crate) fn new() -> Self {
        Self {
            slot: [0; SLOT_BYTES],
            intent: [0; INTENT_BYTES],
            commit: [0; COMMIT_BYTES],
            readback: [0; SELECTOR_BYTES],
        }
    }
}
