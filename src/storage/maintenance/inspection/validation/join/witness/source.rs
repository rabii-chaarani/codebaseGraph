use crate::storage::maintenance::inspection::validation::{CleanupMemory, ReplayWitnesses};

mod keys;
mod replay;

pub(super) struct Input<'a, R: ?Sized> {
    pub(super) replay: &'a R,
    pub(super) memory: &'a CleanupMemory,
}
