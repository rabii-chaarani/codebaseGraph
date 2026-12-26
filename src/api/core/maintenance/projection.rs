use super::*;
pub(in crate::api::core) fn attach_maintenance_projection(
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
        merge(&mut previous, &mut projected);
    }
    payload.insert("maintenance".into(), projected);
}
pub(in crate::api::core) fn merge(
    previous: &mut serde_json::Value,
    projected: &mut serde_json::Value,
) {
    let has_errors = previous
        .get("errors")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|errors| !errors.is_empty());
    if has_errors {
        if let (Some(previous), Some(projected)) =
            (previous.as_object_mut(), projected.as_object_mut())
        {
            fields::prepend(previous, projected);
        }
    }
}
