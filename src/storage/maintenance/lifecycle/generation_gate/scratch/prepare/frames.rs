use std::fs::File;

use crate::storage::locks::FixedFileStamp;
use {
    crate::storage::maintenance::lifecycle::controls::SlotFact,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

pub(super) mod binding;
pub(super) mod recheck;
pub(super) mod selector;
pub(super) mod slots;
pub(super) mod source;

pub(super) struct Selector {
    pub(super) file: File,
    pub(super) image: [u8; SELECTOR_BYTES],
    pub(super) stamp: FixedFileStamp,
}

pub(super) struct Slots {
    pub(super) stamps: [FixedFileStamp; 2],
    pub(super) images: [[u8; SLOT_BYTES]; 2],
    pub(super) decoded: [Option<SlotFact>; 2],
}
