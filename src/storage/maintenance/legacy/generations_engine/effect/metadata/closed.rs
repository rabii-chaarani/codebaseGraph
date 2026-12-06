use super::{Application, FixedControlError, MetadataAction};
use crate::storage::maintenance::legacy::bootstrap::with_closed_source;
use crate::storage::maintenance::legacy::generations_engine::{check_current_facts, lease};

mod publish;

pub(super) fn publish(
    app: &mut Application<'_>,
    action: &mut MetadataAction,
) -> Result<(), FixedControlError> {
    let job = &mut app.job;
    let mode = job.mode;
    let current = job.current;
    let same_root = action.metadata.origin_scope().root == job.closed_version().cache_identity();
    if same_root {
        app.grant.take_entries(action.update.effects())?;
    }
    with_closed_source(
        &mut job.scope,
        job.owner.as_ref().unwrap(),
        app.grant,
        app.memory,
        &mut |authority, grant| {
            check_current_facts(mode, current, authority.directory())?;
            let _lease = lease(authority.member_directory(), mode)?;
            if same_root {
                publish::owned(action, authority.artifact_use_guard(), grant)
            } else {
                publish::separate(action, grant)
            }
        },
    )
}
