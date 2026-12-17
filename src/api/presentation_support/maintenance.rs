use super::*;
pub(super) fn append_maintenance_health_lines(
    lines: &mut Vec<String>,
    payload: &serde_json::Value,
) {
    let Some(summary) = payload.get("maintenance").filter(|value| value.is_object()) else {
        return;
    };
    status(lines, summary);
    buckets(lines, summary);
    for key in ["reasons", "errors"] {
        if let Some(values) = summary.get(key).and_then(serde_json::Value::as_array) {
            for value in values.iter().filter_map(serde_json::Value::as_str) {
                lines.push(format!("maintenance.{key} {}", block_value(value)));
            }
        }
    }
    attempt(lines, summary);
}
fn status(lines: &mut Vec<String>, summary: &serde_json::Value) {
    let fields = [
        "requested",
        "running",
        "pending",
        "observed_at_unix_ms",
        "observation_age_ms",
        "inventory_status",
        "measurement_complete",
        "observation_complete",
    ];
    lines.push(format!(
        "maintenance {}",
        fields
            .into_iter()
            .map(|key| format!("{key}={}", block_optional_payload_scalar(summary, key)))
            .collect::<Vec<_>>()
            .join(" ")
    ));
}
fn attempt(lines: &mut Vec<String>, summary: &serde_json::Value) {
    if let Some(attempt) = summary
        .get("last_attempt")
        .filter(|value| value.is_object())
    {
        let fields = [
            "started_at_unix_ms",
            "finished_at_unix_ms",
            "status",
            "attempted_entries",
            "deleted_entries",
            "reclaimed_allocated_bytes",
            "continuation_phase",
        ];
        lines.push(format!(
            "maintenance.last_attempt {}",
            fields
                .into_iter()
                .map(|key| format!("{key}={}", block_optional_payload_scalar(attempt, key)))
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
}
