use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn hermes_yaml_block_from_endpoint_entries(
    entries: &BTreeMap<String, ManagedHermesEndpoint>,
) -> String {
    let mut lines = vec![
        "# codebaseGraph MCP servers start".to_string(),
        "mcp_servers:".to_string(),
    ];
    for (name, endpoint) in entries {
        lines.push(format!("  {name}:"));
        match endpoint {
            ManagedHermesEndpoint::Http { url } => {
                lines.push(format!("    url: {}", yaml_scalar(url)));
            }
            ManagedHermesEndpoint::Stdio(entry) => {
                lines.push("    type: stdio".to_string());
                lines.push(format!("    command: {}", yaml_scalar(&entry.command)));
                lines.push("    args:".to_string());
                for arg in &entry.args {
                    lines.push(format!("      - {}", yaml_scalar(arg)));
                }
            }
        }
    }
    lines.push("# codebaseGraph MCP servers end".to_string());
    lines.join("\n") + "\n"
}

pub(in crate::api::lifecycle) fn hermes_yaml_block_from_entries(
    entries: &BTreeMap<String, ManagedStdioEntry>,
) -> String {
    let mut lines = vec![
        "# codebaseGraph MCP servers start".to_string(),
        "mcp_servers:".to_string(),
    ];
    for (name, entry) in entries {
        lines.push(format!("  {name}:"));
        lines.push("    type: stdio".to_string());
        lines.push(format!("    command: {}", yaml_scalar(&entry.command)));
        lines.push("    args:".to_string());
        for arg in &entry.args {
            lines.push(format!("      - {}", yaml_scalar(arg)));
        }
    }
    lines.push("# codebaseGraph MCP servers end".to_string());
    lines.join("\n") + "\n"
}

pub(in crate::api::lifecycle) fn yaml_scalar(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}
