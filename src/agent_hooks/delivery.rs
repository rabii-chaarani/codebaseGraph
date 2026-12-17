use super::*;

pub(super) fn cached(event: HookEvent, input: &Value, root: Option<&Path>) -> Value {
    if event == HookEvent::PreToolUse && (!is_vscode_payload(input) || !relevant_tool(input)) {
        return json!({});
    }
    if event == HookEvent::PostToolUse && is_vscode_payload(input) {
        return json!({});
    }
    let Some(root) = root else {
        return json!({});
    };
    let session = input_session_id(input, "");
    take_cached_context(root, &session)
        .map(|context| response(input, context))
        .unwrap_or_else(|| json!({}))
}
fn response(input: &Value, context: String) -> Value {
    if is_vscode_payload(input) {
        json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "additionalContext": context,
            },
            "advisory": true,
        })
    } else {
        json!({"additionalContext": context, "advisory": true})
    }
}
