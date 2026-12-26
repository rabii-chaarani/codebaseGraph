use super::{Application, FixedControlError};
use crate::storage::maintenance::legacy::generations_engine::invalid;

pub(super) fn recover(app: &mut Application<'_>) -> Result<(), FixedControlError> {
    let job = &mut app.job;
    if !job
        .scope
        .recover_publication(job.owner.as_mut(), app.grant, app.memory)?
    {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn complete(app: &mut Application<'_>) -> Result<(), FixedControlError> {
    app.grant.check()?;
    if !app.job.owner.as_ref().unwrap().is_current(app.memory)? {
        return Err(invalid());
    }
    *app.done = true;
    app.report.pending = false;
    Ok(())
}
