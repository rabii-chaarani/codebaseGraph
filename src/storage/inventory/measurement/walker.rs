//! State shared by the manifest scan and successive rooted tree walks.

use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::statistics::Measurement;

mod references;
pub(super) mod roles;
mod selection;
mod session;
mod table;
mod visit;

use selection::Selection;
use table::Slots;

pub(super) struct Walker<'a> {
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
    ids: Slots<16>,
    references: references::KeyIndex,
    pub(super) measurement: Measurement,
    pub(super) unknown_sizes: bool,
    pub(super) selection: Selection<'a>,
}
