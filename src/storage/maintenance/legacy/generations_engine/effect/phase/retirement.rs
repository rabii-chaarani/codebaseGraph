use super::{Application, FixedControlError};
use crate::storage::maintenance::legacy::bootstrap::{
    begin_legacy_retirement, finish_legacy_retirement,
};
use crate::storage::maintenance::legacy::generations_engine::invalid;

pub(super) fn begin(app: &mut Application<'_>) -> Result<(), FixedControlError> {
    let job = &mut app.job;
    let (association, _, _) = job.proof.as_ref().ok_or_else(invalid)?;
    // The owner and full association pin the pair before native custody starts.
    begin_legacy_retirement(
        &mut job.scope,
        job.owner.as_mut().ok_or_else(invalid)?,
        association,
        app.grant,
        app.memory,
    )?;
    Ok(())
}

pub(super) fn finish(app: &mut Application<'_>) -> Result<(), FixedControlError> {
    let job = &mut app.job;
    finish_legacy_retirement(
        &mut job.scope,
        job.owner.as_mut().unwrap(),
        app.grant,
        app.memory,
    )?;
    Ok(())
}
