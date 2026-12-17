use super::*;
pub(crate) fn apply_transition(
    metadata: &mut AgentMemoryMetadata,
    current_memory_id: &str,
    request: &TransitionMemoryRequest,
    replacement: Option<&MemoryRecord>,
) -> Result<(), String> {
    validate_request(request)?;
    let from = metadata.status;
    if !status::allowed(from, request.to_status) {
        return Err(format!(
            "transition from {from:?} to {:?} is not allowed",
            request.to_status
        ));
    }

    update::apply(metadata, current_memory_id, request, replacement)?;
    metadata.status = request.to_status;
    metadata.history.push(MemoryTransition {
        from,
        to: request.to_status,
        actor: request.actor.clone(),
        at: request.transitioned_at.clone(),
        reason: request.reason.clone(),
    });
    Ok(())
}

fn validate_request(request: &TransitionMemoryRequest) -> Result<(), String> {
    require_non_empty("actor", &request.actor)?;
    require_non_empty("transitioned_at", &request.transitioned_at)?;
    require_non_empty("reason", &request.reason)?;
    if request.to_status != MemoryStatus::Superseded && request.replacement_id.is_some() {
        return Err("replacement_id is only valid for supersession".into());
    }

    Ok(())
}
