use super::*;
pub(super) fn resolve(result: &Value) -> Result<(&str, ResolvedMcpTarget), Value> {
    let field = |name: &str, label: &str| {
        result.get(name).and_then(Value::as_str).ok_or_else(|| {
            verification_error(&format!("install response did not contain a {label}"))
        })
    };
    let server_name = field("server_name", "server name")?;
    let client = field("client", "client name")?;
    let scope = field("scope", "scope")?;
    let locality = locality(result)?;
    let target = ResolvedMcpTarget {
        client: client.to_string(),
        scope: scope.to_string(),
        locality,
        path: result
            .get("path")
            .and_then(serde_json::Value::as_str)
            .map(PathBuf::from),
    };
    Ok((server_name, target))
}
fn locality(result: &Value) -> Result<McpTargetLocality, Value> {
    let locality = match result
        .get("target_locality")
        .and_then(serde_json::Value::as_str)
    {
        Some("repository_local") => McpTargetLocality::RepositoryLocal,
        Some("shared") => McpTargetLocality::Shared,
        _ => {
            return Err(verification_error(
                "install response reported an invalid target locality",
            ))
        }
    };
    Ok(locality)
}
