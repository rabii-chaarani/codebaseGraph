pub fn error_exit_code(error: &str) -> i32 {
    const USAGE_ERRORS: &[&str] = &[
        "graph_query is read-only; blocked keyword:",
        "graph_query accepts one read-only statement at a time",
        "graph_query requires a non-empty statement",
        "graph_query parameters must be a JSON object",
        "graph-query --parameters must be a JSON object",
        "failed to resolve repo root",
        "Repository root may not be inside",
        "unknown install option:",
        "unknown reinstall option:",
        "--mcp-client must be",
        "--mcp-client requires",
        "unsupported MCP client:",
        "MCP install scope must be",
        "--instructions-target must be",
        "--instructions-target requires",
    ];
    if USAGE_ERRORS.iter().any(|prefix| error.starts_with(prefix)) {
        2
    } else {
        1
    }
}
