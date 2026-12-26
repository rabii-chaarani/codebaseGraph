use super::application::Application;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::Action;

mod enrollment;
mod observation;
mod retirement;

pub(super) fn advance(app: &mut Application<'_>, action: &Action) -> Result<(), FixedControlError> {
    match action {
        Action::Recover => observation::recover(app)?,
        Action::Enroll => enrollment::apply(app)?,
        Action::Complete => return observation::complete(app),
        Action::Retire => retirement::begin(app)?,
        Action::Finish => retirement::finish(app)?,
        _ => unreachable!("stream and deletion actions are dispatched before source phases"),
    }
    app.report.mutated_entries = 1;
    Ok(())
}
