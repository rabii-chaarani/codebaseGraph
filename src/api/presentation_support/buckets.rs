use super::*;
pub(super) fn buckets(lines: &mut Vec<String>, summary: &serde_json::Value) {
    if let Some(bytes) = summary.get("bytes") {
        for name in [
            "total",
            "retained",
            "potential_reclamation",
            "deferred",
            "unknown",
        ] {
            append_maintenance_bucket(lines, name, &bytes[name]);
        }
        categories(lines, bytes);
    }
}
fn append_maintenance_bucket(lines: &mut Vec<String>, name: &str, bucket: &serde_json::Value) {
    lines.push(format!(
        "maintenance.bytes.{name} logical_bytes={} allocated_bytes={}",
        block_optional_payload_scalar(bucket, "logical_bytes"),
        block_optional_payload_scalar(bucket, "allocated_bytes")
    ));
}
fn categories(lines: &mut Vec<String>, bytes: &serde_json::Value) {
    for name in [
        "active_graph",
        "active_cache",
        "leased_generation",
        "live_run",
        "recovery_evidence",
        "artifact_temporary",
        "legacy_staging",
        "retired_direct",
        "coordination",
        "unknown",
    ] {
        append_maintenance_bucket(
            lines,
            &format!("by_category.{name}"),
            &bytes["by_category"][name],
        );
    }
}
