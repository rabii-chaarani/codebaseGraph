pub fn error_exit_code(error: &str) -> i32 {
    const USAGE_ERRORS: &[&str] = &[
        "failed to resolve repo root",
        "Repository root may not be inside",
        "unknown query option:",
        "unknown search option:",
        "unknown context option:",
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
