use super::*;
pub(super) fn attempt(
    maintenance: &crate::storage::maintenance::MaintenanceClient<
        Arc<crate::coordinator::ExecutionDispatcher>,
    >,
    trigger: crate::storage::maintenance::collection::scheduler::Trigger,
    confirmation: bool,
) -> bool {
    if confirmation {
        maintenance.confirm_and_wait()
    } else {
        maintenance.request(trigger, false);
        maintenance.wait_for_first_attempt();
        true
    }
}
pub(super) fn project(
    mut projection: crate::storage::maintenance::MaintenanceProjection,
    bound: bool,
) -> crate::storage::maintenance::MaintenanceProjection {
    if !bound {
        projection.summary.pending = true;
        projection
            .summary
            .reasons
            .push("legacy_confirmation_not_bound".into());
    }
    projection
}
