use super::*;
pub(super) fn validate_metadata(metadata: &AgentMemoryMetadata) -> Result<(), String> {
    if metadata.version != AGENT_MEMORY_VERSION {
        return Err("agent memory version is unsupported".into());
    }
    if metadata.scope != REPOSITORY_MEMORY_SCOPE {
        return Err("agent memory scope must be repository".into());
    }
    require_non_empty("owner", &metadata.owner)?;
    require_non_empty("created_at", &metadata.created_at)?;
    if metadata.sources.is_empty() {
        return Err("agent memory sources must not be empty".into());
    }
    sources::check(&metadata.sources)?;
    status::validate(metadata)
}
