use super::*;
pub(crate) fn validate_record_request(request: &RecordMemoryRequest) -> Result<(), String> {
    require_non_empty("bundle_id", &request.bundle_id)?;
    validate_memory_id(&request.memory_id)?;
    require_non_empty("title", &request.title)?;
    require_non_empty("body_markdown", &request.body_markdown)?;
    require_non_empty("owner", &request.owner)?;
    require_non_empty("created_at", &request.created_at)?;
    if request.sources.is_empty() {
        return Err("memory sources must not be empty".into());
    }
    sources::check(&request.sources)?;
    sources::supersedes(request)
}
