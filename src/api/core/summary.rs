use super::*;
use crate::storage::maintenance::MaintenanceProjection;
impl ApiCore {
    pub(super) fn summary(
        &self,
        request: &OperationRequest,
        confirmation: bool,
    ) -> Option<MaintenanceProjection> {
        use crate::storage::maintenance::collection::scheduler::Trigger;
        let trigger = Trigger::Completion;
        if let Some(maintenance) = &self.maintenance {
            Some(maintenance.projection())
        } else if self.isolate_materialization {
            self.maintenance_unavailable
                .map(crate::storage::maintenance::MaintenanceProjection::unavailable)
        } else {
            transient_maintenance(request, trigger, confirmation)
        }
    }
}
pub(super) fn mark_unbound(projection: &mut MaintenanceProjection) {
    projection.summary.pending = true;
    projection
        .summary
        .reasons
        .push("legacy_confirmation_not_bound".into());
    projection
        .summary
        .reasons
        .push("legacy_source_capture_busy_or_unavailable".into());
}
