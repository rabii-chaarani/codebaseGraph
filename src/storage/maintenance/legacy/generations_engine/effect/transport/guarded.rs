use super::{Application, FixedControlError, PreparedLegacyStreamStep};
use crate::storage::maintenance::legacy::bootstrap::with_closed_source;
use crate::storage::maintenance::legacy::generations_engine::{
    check_current_facts, invalid, lease,
};
use crate::storage::maintenance::legacy::stream::step::result::CommittedLegacyStreamStep;

pub(super) fn append(
    app: &mut Application<'_>,
    step: &mut PreparedLegacyStreamStep,
) -> Result<CommittedLegacyStreamStep, FixedControlError> {
    let job = &mut app.job;
    let mode = job.mode;
    let current = job.current;
    let owned = !mode.is_direct();
    if owned {
        app.grant.take_entries(step.effects())?;
    }
    with_closed_source(
        &mut job.scope,
        job.owner.as_ref().ok_or_else(invalid)?,
        app.grant,
        app.memory,
        &mut |authority, grant| {
            check_current_facts(mode, current, authority.directory())?;
            let _lease = lease(authority.member_directory(), mode)?;
            if owned {
                step.advance_with_owned_root(authority.artifact_use_guard(), grant)
            } else {
                step.advance(grant)
            }
        },
    )
}
