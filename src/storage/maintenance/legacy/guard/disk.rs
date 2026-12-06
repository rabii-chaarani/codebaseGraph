use super::binding::image::BINDING_BYTES;
use {
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

pub(in crate::storage) const SLOT0: u64 = BINDING_BYTES as u64;
pub(in crate::storage) const SLOT1: u64 = SLOT0 + SLOT_BYTES as u64;
pub(in crate::storage) const SELECTOR: u64 = SLOT1 + SLOT_BYTES as u64;
pub(in crate::storage) const STATE_BYTES: u64 = SELECTOR + SELECTOR_BYTES as u64;

pub(super) fn slot_offset(index: usize) -> u64 {
    [SLOT0, SLOT1][usize::from(index != 0)]
}

pub(super) const fn intent_offset() -> u64 {
    SELECTOR + COMMIT_BYTES as u64
}
