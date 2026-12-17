use super::*;
pub(super) fn verify(result: &Value, expected_root: &Path) -> Result<(), String> {
    let actual = result
        .pointer("/structuredContent/repo_root")
        .and_then(Value::as_str)
        .ok_or_else(|| "graph_health response did not include repository root".to_string())?;
    let actual = Path::new(actual)
        .canonicalize()
        .map_err(|error| format!("graph_health repository root is unreadable: {error}"))?;
    let expected = expected_root
        .canonicalize()
        .map_err(|error| format!("expected repository root is unreadable: {error}"))?;
    if actual != expected {
        return Err(format!(
            "graph_health repository root {} does not match expected {}",
            actual.display(),
            expected.display()
        ));
    }
    Ok(())
}
