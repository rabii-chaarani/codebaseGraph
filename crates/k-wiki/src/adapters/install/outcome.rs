pub fn has_verification_failure(payload: &serde_json::Value) -> bool {
    let failed = |result: &serde_json::Value| {
        result
            .get("verification")
            .and_then(|value| value.get("ok"))
            .and_then(serde_json::Value::as_bool)
            == Some(false)
    };
    payload
        .get("results")
        .and_then(serde_json::Value::as_array)
        .map(|results| results.iter().any(failed))
        .unwrap_or_else(|| failed(payload))
}

pub fn has_partial_migration_failure(payload: &serde_json::Value) -> bool {
    let failed = |result: &serde_json::Value| {
        result.get("action").and_then(serde_json::Value::as_str)
            == Some("installed_but_migration_incomplete")
    };
    payload
        .get("results")
        .and_then(serde_json::Value::as_array)
        .map(|results| results.iter().any(failed))
        .unwrap_or_else(|| failed(payload))
}
