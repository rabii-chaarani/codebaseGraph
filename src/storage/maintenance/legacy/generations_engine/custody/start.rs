use super::{append, resume};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::generations_engine::plan::Preparation;
use crate::storage::maintenance::legacy::generations_engine::{invalid, Job, LegacyNativeWork};
use crate::storage::maintenance::legacy::stream::protocol::LegacyStreamHeader;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

#[inline(never)]
pub(in super::super) fn prepare(
    preparation: &Preparation<'_>,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    if job.direct_retirement_completed() {
        return LegacyNativeWork::prepare_completion(job, preparation.memory);
    }
    let header = metadata
        .payload()
        .and_then(|bytes| LegacyStreamHeader::decode(bytes).ok())
        .ok_or_else(invalid)?;
    if !header.done() && !header.pending() {
        return resume::resume(job, metadata, header, preparation.memory);
    }
    append::work(preparation, job, &metadata, &header)
}
