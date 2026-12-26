use super::super::super::super::super::{stream, CleanupMemory, MemoryBox};
use super::FixedControlError;

#[inline(never)]
pub(super) fn boxed_staging_header(
    metadata: &crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<stream::LegacyStreamHeader>>, FixedControlError> {
    metadata
        .payload()
        .and_then(|payload| stream::LegacyStreamHeader::decode(payload).ok())
        .map(|header| MemoryBox::new(header, memory).map_err(FixedControlError::Resource))
        .transpose()
}
