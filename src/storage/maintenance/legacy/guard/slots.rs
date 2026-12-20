mod bytes;
mod decode;
mod read;

use crate::storage::maintenance::lifecycle::controls::{
    CommitFact, IntentFact, SlotFact, COMMIT_BYTES, SELECTOR_BYTES, SLOT_BYTES,
};

pub(super) struct Images {
    slots: [[u8; SLOT_BYTES]; 2],
    selector: [u8; SELECTOR_BYTES],
}

pub(super) struct Facts {
    pub(super) slots: [Option<SlotFact>; 2],
    pub(super) commit: Option<CommitFact>,
    pub(super) intent: Option<IntentFact>,
}
