use super::{invalid, BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::{actions, boxed};
use crate::storage::maintenance::lifecycle::admission::prepare_metadata_control;

pub(super) fn prepare(bound: BoundJob<'_, '_>) -> WorkResult {
    let control = &bound.verified.control;
    let memory = bound.preparation.memory;
    let metadata = bound.metadata;
    let update = boxed(
        prepare_metadata_control(
            &metadata.origin_scope(),
            metadata.committed().ok_or_else(invalid)?,
            &control.cursor,
            memory,
        )?,
        memory,
    )?;
    let len = if bound.verified.original.is_none() {
        0
    } else {
        control.offset + 4096
    };
    actions::metadata(bound.job, metadata, update, Some(len), memory)
}
