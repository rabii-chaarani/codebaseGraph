use super::*;
pub(super) fn attach_coordinator_status(
    response: &mut OperationResponse,
    state: &CoordinatorState,
    dispatcher: &ExecutionDispatcher,
) {
    if response.operation != "health" {
        return;
    }
    let status = serde_json::json!({
        "role": "owner",
        "pid": state.pid,
        "endpoint": state.endpoint.to_string(),
    });
    if let Some(structured) = response.payload.get_mut("structured") {
        if let Some(object) = structured.as_object_mut() {
            object.insert("coordinator".to_string(), status);
            object.insert("query_execution".to_string(), dispatcher.report());
        }
    } else if let Some(object) = response.payload.as_object_mut() {
        object.insert("coordinator".to_string(), status);
        object.insert("query_execution".to_string(), dispatcher.report());
    }
}
