use super::application::Application;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::step::PreparedLegacyStreamStep;

mod guarded;

pub(super) fn association(
    app: &mut Application<'_>,
    step: &mut PreparedLegacyStreamStep,
) -> Result<(), FixedControlError> {
    *app.committed = Some(step.advance(app.grant)?);
    app.report.mutated_entries = 1;
    Ok(())
}

pub(super) fn custody(
    app: &mut Application<'_>,
    step: &mut PreparedLegacyStreamStep,
) -> Result<(), FixedControlError> {
    *app.committed = Some(guarded::append(app, step)?);
    app.report.mutated_entries = 1;
    Ok(())
}
