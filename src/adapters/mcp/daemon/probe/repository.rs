use std::path::{Path, PathBuf};
pub(super) fn verify(graph_health: &serde_json::Value, expected_root: &Path) -> Result<(), String> {
    let actual_root = graph_health
        .pointer("/result/structuredContent/repo_root")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            "HTTP graph_health response did not contain structured repository root".to_string()
        })?;
    let actual_root = PathBuf::from(actual_root)
        .canonicalize()
        .map_err(|error| format!("HTTP graph_health repository root is not readable: {error}"))?;
    let expected_root = expected_root
        .canonicalize()
        .map_err(|error| format!("expected daemon repository root is not readable: {error}"))?;
    if actual_root != expected_root {
        return Err(format!(
            "HTTP graph_health repository root {} does not match expected {}",
            actual_root.display(),
            expected_root.display()
        ));
    }
    Ok(())
}
pub(super) fn check(
    health: &serde_json::Value,
    expected_fingerprint: Option<&str>,
) -> Result<(), String> {
    if health.get("server").and_then(serde_json::Value::as_str) != Some("codebase-graph") {
        return Err("HTTP endpoint did not identify itself as codebase-graph".to_string());
    }
    if let Some(expected) = expected_fingerprint {
        if health
            .get("repository_fingerprint")
            .and_then(serde_json::Value::as_str)
            != Some(expected)
        {
            return Err(
                "HTTP endpoint repository fingerprint does not match setup config".to_string(),
            );
        }
    }
    Ok(())
}
