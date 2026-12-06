use super::selection::Selection;
use std::path::PathBuf;
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation,
    crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding,
};

mod allocate;

/// Advisory owners are Send; no directory/lock authority survives preparation.
pub(crate) struct PreparedGeneration {
    pub(super) binding: MemoryBox<PreparedTargetBinding>,
    pub(super) scoped: MemoryBox<PreparedScopedInvalidation>,
    pub(super) storage: PathBuf,
    pub(super) selection: Selection,
    pub(super) _floor: MemoryReservation,
}

mod access;
