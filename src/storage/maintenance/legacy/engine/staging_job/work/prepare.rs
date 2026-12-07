use super::super::super::{
    Action, CandidateReport, CleanupMemory, FixedControlError, LegacyWork, MemoryBox,
};
use super::{StagingAction, StagingJob, StagingWork};

#[inline(never)]
pub(in crate::storage::maintenance::legacy::engine::staging_job) fn staging_work(
    job: MemoryBox<StagingJob>,
    action: StagingAction,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyWork>>, FixedControlError> {
    let floor = memory
        .reserve(std::mem::size_of::<LegacyWork>() + 8192)
        .map_err(FixedControlError::Resource)?;
    let staging = prepare_action(job, action, memory)?;
    MemoryBox::new(
        LegacyWork {
            action: Action::Staging(staging),
            memory: memory.clone(),
            report: CandidateReport {
                pending: true,
                ..CandidateReport::default()
            },
            _floor: floor,
        },
        memory,
    )
    .map(Some)
    .map_err(FixedControlError::Resource)
}

fn prepare_action(
    job: MemoryBox<StagingJob>,
    action: StagingAction,
    memory: &CleanupMemory,
) -> Result<MemoryBox<StagingWork>, FixedControlError> {
    MemoryBox::new(
        StagingWork {
            job: Some(job),
            action,
            result: MemoryBox::new(None, memory).map_err(FixedControlError::Resource)?,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
