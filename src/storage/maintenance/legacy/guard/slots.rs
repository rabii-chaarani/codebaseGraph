mod bytes;
mod decode;
mod read;

use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::IntentFact,
    crate::storage::maintenance::lifecycle::controls::SlotFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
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
