mod bind;
mod references;

use super::super::control::Control;
use super::super::{CleanupMemory, MaintenanceTarget, MemoryBox, RootedDirectory};
use crate::storage::maintenance::lifecycle::{
    admission::PreparedPrivateMetadata,
    ownership::{ReferenceDomain, ReferenceEpoch},
};

pub(super) struct Probe<'a> {
    pub(super) target: &'a MaintenanceTarget,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) expected: &'a ReferenceEpoch,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}

pub(super) struct ArtifactSlot {
    pub(super) metadata: MemoryBox<PreparedPrivateMetadata>,
    pub(super) root: RootedDirectory,
    pub(super) control: Control,
}
