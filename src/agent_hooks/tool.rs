use super::*;
pub(super) fn relevant_tool(input: &Value) -> bool {
    let name = get_string(input, &["tool_name", "toolName", "tool", "name"])
        .unwrap_or("")
        .to_ascii_lowercase();
    name.is_empty()
        || [
            "edit",
            "write",
            "patch",
            "replace",
            "read",
            "grep",
            "glob",
            "view",
            "bash",
            "shell",
            "terminal",
            "runin",
            "createfile",
            "create_file",
            "create",
        ]
        .iter()
        .any(|term| name.contains(term))
}

pub(super) fn is_vscode_payload(input: &Value) -> bool {
    input.get("tool_name").is_some()
        || input.get("hook_event_name").is_some()
        || input.get("workspace_folder").is_some()
}
