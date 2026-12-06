use super::{Application, FixedControlError};
use crate::storage::locks::FixedControlProblem;
use crate::storage::maintenance::legacy::bootstrap::{self as source, LegacyEnrollmentAuthority};
use crate::storage::maintenance::legacy::generations_engine::{check_current_facts, lease};

mod acquire;

pub(super) fn apply(app: &mut Application<'_>) -> Result<(), FixedControlError> {
    let mode = app.job.mode;
    let current = app.job.current;
    let mut check = |authority: &LegacyEnrollmentAuthority<'_>, _grant: &mut _| {
        check_current_facts(mode, current, authority.directory())?;
        let _lease = lease(authority.member_directory(), mode)?;
        Ok(())
    };
    match acquire::enroll(app, &mut check) {
        Ok(owner) => app.job.owner = Some(owner),
        Err(FixedControlError::Invalid(FixedControlProblem::Busy))
            if app.job.scope.enrollment_pending() => {}
        Err(error) => return Err(error),
    }
    Ok(())
}
