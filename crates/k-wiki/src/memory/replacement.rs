use super::*;
pub(super) fn validated_id(
    current_memory_id: &str,
    request: &TransitionMemoryRequest,
    replacement: Option<&MemoryRecord>,
) -> Result<String, String> {
    let replacement_id = request
        .replacement_id
        .as_deref()
        .ok_or_else(|| "supersession requires replacement_id".to_string())?;
    let replacement =
        replacement.ok_or_else(|| "supersession replacement was not found".to_string())?;
    if replacement.status != MemoryStatus::Active {
        return Err("supersession replacement must be active".into());
    }
    if replacement.bundle_id != request.bundle_id {
        return Err("supersession replacement must be in the same bundle".into());
    }
    if replacement.memory_id != replacement_id {
        return Err("supersession replacement does not match replacement_id".into());
    }
    if !replacement
        .supersedes
        .iter()
        .any(|memory_id| memory_id == current_memory_id)
    {
        return Err("replacement must declare the memory it supersedes".into());
    }
    Ok(replacement_id.to_owned())
}
