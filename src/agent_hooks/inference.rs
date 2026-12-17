use super::*;
pub(super) fn infer(input: &Value) -> HookEvent {
    // Copilot CLI's native camelCase payloads identify the configured event by
    // shape rather than including a hook-event-name field. Keep this inference
    // deliberately narrow so arbitrary malformed input remains a no-op.

    let has = |keys: &[&str]| keys.iter().any(|key| input.get(*key).is_some());
    if input.get("prompt").and_then(Value::as_str).is_some() {
        HookEvent::UserPromptSubmit
    } else if has(&["toolResult", "tool_result", "tool_response"]) {
        HookEvent::PostToolUse
    } else if has(&["toolName", "tool_name", "toolArgs", "tool_input"]) {
        HookEvent::PreToolUse
    } else if has(&["agentName", "agent_id", "agent_type"]) {
        HookEvent::SubagentStart
    } else if has(&["source", "initialPrompt"]) {
        HookEvent::SessionStart
    } else {
        HookEvent::Other
    }
}
