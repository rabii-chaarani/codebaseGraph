use super::selection::Selection;
use crate::storage::maintenance::{
    collection::budget::{MemoryBox, MemoryReservation},
    lifecycle::admission::{PreparedScopedInvalidation, PreparedTargetBinding},
};
use std::path::PathBuf;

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
