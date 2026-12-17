use super::*;
pub(super) fn hook_output(client: AgentHookClient, event: HookEvent, context: String) -> Value {
    let context = truncate_chars(
        &format!("[codebaseGraph advisory]\n{context}"),
        MAX_CONTEXT_CHARS,
    );
    if matches!(client, AgentHookClient::Codex | AgentHookClient::Claude) {
        let hook_event_name = match event {
            HookEvent::SessionStart => "SessionStart",
            HookEvent::UserPromptSubmit => "UserPromptSubmit",
            HookEvent::PreToolUse => "PreToolUse",
            HookEvent::SubagentStart => "SubagentStart",
            HookEvent::PostToolUse => "PostToolUse",
            HookEvent::Other => "Unknown",
        };
        json!({
            "hookSpecificOutput": {
                "hookEventName": hook_event_name,
                "additionalContext": context,
            },
            "advisory": true,
        })
    } else {
        json!({"additionalContext": context, "advisory": true})
    }
}

pub(super) fn hook_fallback(
    client: AgentHookClient,
    event: HookEvent,
    message: impl AsRef<str>,
) -> Value {
    let context = format!(
        "{}\nGraph lookup was non-blocking; continue with bounded local discovery.",
        message.as_ref()
    );
    hook_output(client, event, context)
}

pub(super) fn value_text(value: &Value) -> String {
    value
        .pointer("/content/0/text")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            value
                .pointer("/structuredContent")
                .filter(|value| !value.is_null())
                .and_then(|value| serde_json::to_string(value).ok())
        })
        .unwrap_or_else(|| serde_json::to_string(value).unwrap_or_default())
}
