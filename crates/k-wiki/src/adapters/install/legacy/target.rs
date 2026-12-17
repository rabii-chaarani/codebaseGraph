use super::*;
pub(super) fn shared_cleanup_target(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
) -> Result<Option<ResolvedMcpTarget>, String> {
    match target.client.as_str() {
        "codex" => resolve_mcp_target("codex", "user", descriptor, None).map(Some),
        "claude" | "claude-project" => {
            resolve_mcp_target("claude", "local", descriptor, None).map(Some)
        }
        "generic" => resolve_mcp_target("generic", "local", descriptor, None).map(Some),
        "hermes" | "lmstudio" | "openclaw" => {
            resolve_mcp_target(&target.client, "user", descriptor, None).map(Some)
        }
        _ => Ok(None),
    }
}
impl LegacyMigration {
    pub(in crate::adapters::install) fn recovery_payload(
        &self,
        install_payload: &serde_json::Value,
    ) -> serde_json::Value {
        let (shared_target, preserved_as) = match self {
            Self::None => return serde_json::Value::Null,
            Self::Remove { target } => (target, None),
            Self::Rename {
                target,
                destination_name,
            } => (target, Some(destination_name.as_str())),
        };
        json!({
            "instruction": "The repository-local registration is valid. Restore access to the shared configuration, resolve any destination conflict, and rerun the same install command; the local write is idempotent.",
            "local_config": install_payload.get("path").cloned().unwrap_or(serde_json::Value::Null),
            "shared_config": shared_target.path.as_ref().map(|path| path.to_string_lossy().to_string()),
            "legacy_name": DEFAULT_SERVER_NAME,
            "preserved_as": preserved_as,
        })
    }
}
