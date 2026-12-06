use crate::api::contracts::{OperationRequest, OperationResponse};
use crate::protocol::MaintenanceSummary;
use std::sync::Arc;

/// Declared before execution resources so unwind requests maintenance only
/// after the producer/read stack has released them. Normal completion disarms
/// this fixed handle before projecting its newly queued state.
pub(super) struct MaintenanceCompletion<'a> {
    pub(super) client: Option<
        &'a crate::storage::maintenance::MaintenanceClient<
            Arc<crate::coordinator::ExecutionDispatcher>,
        >,
    >,
}
impl MaintenanceCompletion<'_> {
    pub(super) fn request(&mut self) {
        if let Some(client) = self.client.take() {
            client.request(
                crate::storage::maintenance::collection::scheduler::Trigger::Completion,
                false,
            );
        }
    }
}
impl Drop for MaintenanceCompletion<'_> {
    fn drop(&mut self) {
        self.request();
    }
}

pub(super) fn transient_maintenance(
    request: &OperationRequest,
    trigger: crate::storage::maintenance::collection::scheduler::Trigger,
    confirmation: bool,
) -> Option<crate::storage::maintenance::MaintenanceProjection> {
    let selector = request.repo_selector()?;
    let identity = crate::api::context::RepositoryIdentity::capture(selector).ok()?;
    let unavailable = || {
        Some(
            crate::storage::maintenance::MaintenanceProjection::unavailable(
                crate::storage::maintenance::collection::scheduler::DriverError::ResourceLimit,
            ),
        )
    };
    let memory = match crate::storage::maintenance::collection::budget::CleanupMemory::new(
        crate::storage::maintenance::MAINTENANCE_MEMORY_BYTES,
    ) {
        Ok(memory) => memory,
        Err(_) => return unavailable(),
    };
    let target = match identity.maintenance_target(&memory) {
        Ok(target) => target,
        Err(_) => return unavailable(),
    };
    let dispatcher = Arc::new(crate::coordinator::ExecutionDispatcher::default());
    match crate::storage::maintenance::start_controller(target, memory, dispatcher, false) {
        Ok((mut runtime, maintenance)) => {
            let bound = if confirmation {
                maintenance.confirm_and_wait()
            } else {
                maintenance.request(trigger, false);
                maintenance.wait_for_first_attempt();
                true
            };
            runtime.stop_and_join();
            let mut projection = maintenance.projection();
            if !bound {
                projection.summary.pending = true;
                projection
                    .summary
                    .reasons
                    .push("legacy_confirmation_not_bound".into());
            }
            Some(projection)
        }
        Err(error) => Some(crate::storage::maintenance::MaintenanceProjection::unavailable(error)),
    }
}

pub(super) fn attach_maintenance_projection(
    response: &mut OperationResponse,
    summary: &MaintenanceSummary,
) {
    let Some(payload) = response.payload.as_object_mut() else {
        return;
    };
    let mut projected = serde_json::to_value(summary).expect("fixed maintenance summary");
    // The native operation may already own a secondary janitor
    // error after verified publication. Preserve those actual
    // errors by moving caller-output values, without cloning
    // their possibly long filesystem messages into the worker
    // cache or its bounded projection. Current measurements and
    // attempt state still come from the real controller.
    if let Some(mut previous) = payload.remove("maintenance") {
        let has_errors = previous
            .get("errors")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|errors| !errors.is_empty());
        if has_errors {
            if let (Some(previous), Some(projected)) =
                (previous.as_object_mut(), projected.as_object_mut())
            {
                for field in ["errors", "reasons"] {
                    if let Some(serde_json::Value::Array(mut values)) = previous.remove(field) {
                        if field == "reasons" {
                            values.retain(|value| {
                                value.as_str()
                                    != Some("artifact_collection_requires_owned_maintenance")
                            });
                        }
                        if let Some(serde_json::Value::Array(current)) = projected.get_mut(field) {
                            values.append(current);
                            *current = values;
                        }
                    }
                }
            }
        }
    }
    payload.insert("maintenance".into(), projected);
}
