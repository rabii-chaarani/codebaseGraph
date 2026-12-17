use super::*;

pub(in crate::adapters::install) fn merge_legacy_migration_result(
    payload: &mut serde_json::Value,
    migration_result: Result<Option<serde_json::Value>, String>,
    dry_run: bool,
    migration_recovery: serde_json::Value,
) -> Result<(), String> {
    match migration_result {
        Ok(Some(shared_cleanup)) => merge(payload, shared_cleanup),
        Ok(None) => {}
        Err(error) if !dry_run => {
            payload["action"] = json!("installed_but_migration_incomplete");
            payload["legacy_cleanup"] = json!({
                "action": "failed",
                "error": error,
                "recovery": migration_recovery,
            });
        }
        Err(error) => return Err(error),
    }
    Ok(())
}

fn merge(payload: &mut serde_json::Value, shared_cleanup: serde_json::Value) {
    let mut legacy_cleanup = payload
        .get("legacy_cleanup")
        .cloned()
        .unwrap_or_else(|| json!({}));
    if let Some(action) = shared_cleanup
        .get("effective_action")
        .and_then(serde_json::Value::as_str)
    {
        legacy_cleanup["action"] = json!(action);
    }
    if let Some(preserved_as) = shared_cleanup.get("preserved_as") {
        legacy_cleanup["preserved_as"] = preserved_as.clone();
    }
    legacy_cleanup["shared_target"] = shared_cleanup;
    payload["legacy_cleanup"] = legacy_cleanup;
}
