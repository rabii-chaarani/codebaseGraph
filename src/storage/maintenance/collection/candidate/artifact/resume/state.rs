use super::super::super::MemoryBox;
use super::super::slot::{ArtifactSlot, Probe};
use crate::storage::maintenance::{
    collection::journal::RetirementLeaf, lifecycle::admission::PreparedCanonical,
};

pub(super) struct Resume<'a> {
    pub(super) probe: &'a Probe<'a>,
    pub(super) slot: ArtifactSlot,
    pub(super) ready: MemoryBox<PreparedCanonical>,
    pub(super) leaf: RetirementLeaf,
}
