use super::{member, publish, Application, FixedControlError, RootAction};
use crate::storage::maintenance::legacy::bootstrap::with_legacy_root_completion;
use crate::storage::maintenance::legacy::generations_engine::{check_current_facts, invalid};

pub(super) fn complete(
    app: &mut Application<'_>,
    action: &mut RootAction,
) -> Result<(), FixedControlError> {
    let job = &mut app.job;
    let (mode, current) = (job.mode, job.current);
    let owner = job.owner.as_ref().ok_or_else(invalid)?;
    let identity = job.closed_version().member_identity();
    with_legacy_root_completion(
        &mut job.scope,
        owner,
        app.grant,
        app.memory,
        &mut |authority, grant| {
            check_current_facts(mode, current, authority.directory())?;
            let _directory = member::remove(
                authority.member_parent(),
                authority.member_name(),
                identity,
                action,
                grant,
            )?;
            publish::complete(
                action,
                authority.artifact_use_guard().ok_or_else(invalid)?,
                grant,
            )
        },
    )
}
