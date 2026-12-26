use super::application::Application;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::with_closed_source;
use crate::storage::maintenance::legacy::generations_engine::{invalid, LeafAction};

pub(in super::super) mod cache;
mod edit;
mod publish;
mod source;

#[inline(never)]
pub(super) fn advance(
    app: &mut Application<'_>,
    action: &mut LeafAction,
) -> Result<(), FixedControlError> {
    let job = &mut app.job;
    let same_root = action.metadata.origin_scope().root == job.closed_version().cache_identity();
    let mode = job.mode;
    let current = job.current;
    // Reserve the atomic effect unit before admitting the actual source kernel.
    if same_root {
        app.grant.take_entries(action.update.effects() + 5)?;
    }
    with_closed_source(
        &mut job.scope,
        job.owner.as_ref().unwrap(),
        app.grant,
        app.memory,
        &mut |authority, grant| source::apply(authority, action, grant, mode, current, same_root),
    )?;
    app.report.mutated_entries = 1;
    if action.file.is_some() {
        app.report.reclaimed_entries = 1;
        app.report.reclaimed_bytes = action.control.stamp.ok_or_else(invalid)?.len();
    }
    Ok(())
}
