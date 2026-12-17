pub(super) fn name(line: &str, http: bool) -> Option<&str> {
    if line.starts_with("    ") || (!http && line.trim() == "args:") {
        return None;
    }
    line.strip_prefix("  ")?.strip_suffix(':')
}
pub(super) fn skip(trimmed: &str, start: &str, end: &str) -> bool {
    [start, end, "mcp_servers:"].contains(&trimmed)
}
