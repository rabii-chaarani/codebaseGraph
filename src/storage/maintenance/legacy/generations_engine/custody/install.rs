use super::super::{actions, control_update, Job, LegacyNativeWork};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::legacy::stream::protocol::LegacyStreamHeader;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

mod initial;

pub(in super::super) fn install_control(
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    original: LegacyStreamHeader,
    frame: [u8; 32],
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    let control = initial::control(&job, &original, frame, metadata.origin_scope().incarnation)?;
    let update = control_update(&metadata, &control, memory)?;
    actions::metadata(job, metadata, update, None, memory)
}
