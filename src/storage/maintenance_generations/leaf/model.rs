use super::selection::Selection;
use crate::storage::maintenance_admission::{PreparedScopedInvalidation, PreparedTargetBinding};
use crate::storage::maintenance_budget::{MemoryBox, MemoryReservation};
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
