use super::application::Application;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::actions::MetadataAction;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

mod closed;
mod removed;
mod update;

pub(super) fn publish(
    app: &mut Application<'_>,
    action: &mut MetadataAction,
) -> Result<(), FixedControlError> {
    if app.job.closed_version().phase() == LegacyPhase::Removed {
        removed::publish(app, action)?;
    } else {
        closed::publish(app, action)?;
    }
    app.report.mutated_entries = 1;
    if action.reset.is_some() {
        *app.done = true;
        app.report.pending = false;
    }
    Ok(())
}
