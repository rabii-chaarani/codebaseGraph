mod bind;
mod references;

use super::super::control::Control;
use super::super::{MemoryBox, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
pub(super) use crate::storage::maintenance::preparation::Preparation as Probe;

pub(super) struct ArtifactSlot {
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(super) root: RootedDirectory,
    pub(super) control: Control,
}
