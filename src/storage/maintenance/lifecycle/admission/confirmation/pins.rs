mod recheck;
mod stamp;

use super::super::{Entry, MemoryReservation};
use super::LegacyConfirmationSource;
use std::fs::File;

pub(super) use stamp::check;

/// Observational source pins prevent inode ABA while a true demand is queued.
/// No lock is held and this owner must be disposed outside execution authority.
pub(crate) struct PreparedLegacyConfirmationSource {
    pub(super) entries: [Entry; 5],
    pub(in crate::storage::maintenance::lifecycle::admission) pins: [Option<File>; 5],
    pub(super) facts: LegacyConfirmationSource,
    pub(super) _memory: MemoryReservation,
}
