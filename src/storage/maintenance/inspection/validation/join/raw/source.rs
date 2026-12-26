use crate::storage::maintenance::inspection::validation::{CleanupMemory, ReplayEvents};

mod digest;
mod replay;

pub(super) struct Input<'a, S: ?Sized> {
    pub(super) source: &'a S,
    pub(super) memory: &'a CleanupMemory,
    pub(super) forced: bool,
}
