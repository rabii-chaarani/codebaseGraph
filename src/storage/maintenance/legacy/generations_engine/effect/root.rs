use super::application::Application;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::RootAction;

mod guarded;
mod member;
mod publish;

#[inline(never)]
pub(super) fn advance(
    app: &mut Application<'_>,
    action: &mut RootAction,
) -> Result<(), FixedControlError> {
    app.grant.take_entries(action.update.effects() + 12)?;
    guarded::complete(app, action)?;
    app.report.mutated_entries = 1;
    app.report.reclaimed_entries = 1;
    Ok(())
}
