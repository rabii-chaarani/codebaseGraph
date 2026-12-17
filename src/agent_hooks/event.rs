use super::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HookEvent {
    SessionStart,
    UserPromptSubmit,
    PreToolUse,
    PostToolUse,
    SubagentStart,
    Other,
}

pub(super) fn event_from_input(input: &Value) -> HookEvent {
    let event = ["hook_event_name", "hookEventName", "event", "type", "name"]
        .iter()
        .find_map(|key| input.get(*key).and_then(Value::as_str))
        .unwrap_or("")
        .to_ascii_lowercase()
        .replace(['_', '-'], "");
    let explicit = match event.as_str() {
        "sessionstart" | "session" => HookEvent::SessionStart,
        "userpromptsubmit" | "userpromptsubmitted" | "prompt" | "userprompt" => {
            HookEvent::UserPromptSubmit
        }
        "pretooluse" | "pretool" => HookEvent::PreToolUse,
        "posttooluse" | "posttool" => HookEvent::PostToolUse,
        "subagentstart" | "subagent" => HookEvent::SubagentStart,
        _ => HookEvent::Other,
    };
    if explicit != HookEvent::Other {
        return explicit;
    }
    inference::infer(input)
}
