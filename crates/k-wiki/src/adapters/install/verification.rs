use super::*;
use serde_json::Value;
mod descriptor;
mod launch;
mod registration;
mod report;
mod requests;
mod schema;
mod target;
pub(super) fn attach_install_verification(
    result: &mut serde_json::Value,
    request: &McpInstallRequest,
    bundle_root: &Path,
) {
    if !request.verify {
        return;
    }
    let manual = result.get("target_locality").and_then(Value::as_str) == Some("manual");
    if request.dry_run || manual {
        let reason = if request.dry_run {
            "dry_run"
        } else {
            "manual_client"
        };
        result["verification"] = json!({"ok":true,"skipped":true,"reason":reason});
        return;
    }
    result["verification"] = verify_installed_server(result, bundle_root);
    if result["verification"]["ok"].as_bool() == Some(false)
        && result.get("action").and_then(serde_json::Value::as_str)
            != Some("installed_but_migration_incomplete")
    {
        result["action"] = json!("installed_but_unverified");
    }
}
pub(super) fn verify_installed_server(result: &Value, bundle_root: &Path) -> Value {
    probe::verify(result, bundle_root).unwrap_or_else(|error| error)
}
fn verification_error(message: &str) -> serde_json::Value {
    json!({"ok": false, "error": message})
}
mod probe;
