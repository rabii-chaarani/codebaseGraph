use super::*;
pub(super) fn attach(payload: &mut Value, materialization: Value) {
    payload["database_written"] = json!(materialization
        .get("database_written")
        .cloned()
        .unwrap_or(json!(false)));
    payload["skipped"] = json!(materialization.get("skipped").cloned().unwrap_or(json!(0)));
    payload["node_rows"] = json!(materialization
        .get("node_rows")
        .cloned()
        .unwrap_or(json!(0)));
    payload["edge_rows"] = json!(materialization
        .get("edge_rows")
        .cloned()
        .unwrap_or(json!(0)));
    payload["connector_rows"] = json!(materialization
        .get("connector_rows")
        .cloned()
        .unwrap_or(json!(0)));
    payload["diagnostics"] = json!(materialization
        .get("diagnostics")
        .cloned()
        .unwrap_or(json!([])));
    payload["materialization"] = materialization;
}
