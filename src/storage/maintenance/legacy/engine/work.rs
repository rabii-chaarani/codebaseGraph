use crate::storage::maintenance::legacy::engine::{
    Action, CandidateReport, CleanupMemory, FixedControlError, LegacyWork, MemoryBox,
};

mod advance;
mod enrollment;
mod finish;

pub(crate) use finish::finish_work;

pub(super) fn pending(
    action: Action,
    memory: &CleanupMemory,
) -> Result<MemoryBox<LegacyWork>, FixedControlError> {
    let floor = memory
        .reserve(std::mem::size_of::<LegacyWork>() + 8192)
        .map_err(FixedControlError::Resource)?;
    MemoryBox::new(
        LegacyWork {
            action,
            memory: memory.clone(),
            report: CandidateReport {
                pending: true,
                ..CandidateReport::default()
            },
            _floor: floor,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
