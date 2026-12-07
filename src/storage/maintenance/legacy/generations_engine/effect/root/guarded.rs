use super::{member, publish, Application, FixedControlError, RootAction};
use crate::storage::maintenance::legacy::bootstrap::with_legacy_root_completion;
use crate::storage::maintenance::legacy::generations_engine::{check_current_facts, invalid};

pub(super) fn complete(
    app: &mut Application<'_>,
    action: &mut RootAction,
) -> Result<(), FixedControlError> {
    let job = &mut app.job;
    let mode = job.mode;
    let current = job.current;
    let identity = job.closed_version().member_identity();
    with_legacy_root_completion(
        &mut job.scope,
        job.owner.as_ref().unwrap(),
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
