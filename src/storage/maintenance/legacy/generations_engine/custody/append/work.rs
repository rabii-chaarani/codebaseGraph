use super::{prepare::prepare, step::prepare_step};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::generations_engine::plan::Preparation;
use crate::storage::maintenance::legacy::generations_engine::{Job, LegacyNativeWork};
use crate::storage::maintenance::legacy::stream::protocol::LegacyStreamHeader;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

pub(in super::super) fn work(
    preparation: &Preparation<'_>,
    job: MemoryBox<Job>,
    metadata: &PreparedPrivateMetadata,
    header: &LegacyStreamHeader,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    let memory = preparation.memory;
    let version = job.closed_version();
    let append = prepare(metadata, &job, version, header, memory)?;
    let step = prepare_step(
        preparation.target,
        metadata,
        &append,
        header.pending(),
        memory,
    )?;
    LegacyNativeWork::prepare_custody(job, step, memory)
}
