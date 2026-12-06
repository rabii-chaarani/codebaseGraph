use super::{BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::{actions, control_update};

pub(super) fn control(bound: BoundJob<'_, '_>) -> WorkResult {
    let memory = bound.preparation.memory;
    let update = control_update(&bound.metadata, &bound.verified.control, memory)?;
    actions::metadata(bound.job, bound.metadata, update, None, memory)
}
