use super::super::{Job, LegacyNativeWork};
use super::install::install_control;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use crate::storage::maintenance::legacy::stream::protocol::LegacyStreamHeader;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

mod checkpoint;

pub(in super::super) fn resume(
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    header: LegacyStreamHeader,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    let version = job.closed_version();
    let checkpoint = checkpoint::verify(&metadata, &job, version, &header, memory)?;
    let original = checkpoint.original;
    install_control(job, metadata, original, header.chain_digest(), memory)
}
