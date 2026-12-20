use super::{prepare::prepare, step::prepare_step};
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::MemoryBox,
        legacy::{
            generations_engine::{plan::Preparation, Job, LegacyNativeWork},
            stream::protocol::LegacyStreamHeader,
        },
        lifecycle::admission::PreparedPrivateMetadata,
    },
};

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
