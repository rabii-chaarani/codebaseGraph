mod entries;
mod image;
mod resources;
mod stream;

use super::super::{
    AdmissionError, CleanupMemory, MaintenanceTarget, MemoryBox, RootOriginBinding,
};
use super::PreparedPrivateMetadata;

/// Compatibility value API; shipping stream callers retain the charged owner.
#[inline(never)]
pub(crate) fn prepare_private_metadata(
    target: &MaintenanceTarget,
    origin: &RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<PreparedPrivateMetadata, AdmissionError> {
    prepare_private_metadata_boxed(target, origin, memory).map(MemoryBox::into_inner)
}

#[inline(never)]
pub(crate) fn prepare_private_metadata_boxed(
    target: &MaintenanceTarget,
    origin: &RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedPrivateMetadata>, AdmissionError> {
    let mut initial = resources::Initial::new(target, origin, memory)?;
    let found = entries::Captured::observe(
        initial.domain.artifact_root(),
        origin,
        &mut initial.read,
        &mut initial.scratch,
    )?;
    let images = image::capture(&found.slots, origin, memory, &mut initial.scratch)?;
    let stream = stream::observe(
        initial.domain.artifact_root(),
        &found.publisher,
        &mut initial.scratch,
    )?;
    resources::assemble(*origin, initial, found, images, stream, memory)
}
