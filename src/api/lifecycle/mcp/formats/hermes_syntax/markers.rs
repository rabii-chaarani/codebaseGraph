pub(super) fn validate_hermes_managed_markers(existing: &str) -> Result<(), String> {
    let mut complete_blocks = 0;
    for (start_marker, end_marker) in PAIRS {
        match (existing.find(start_marker), existing.find(end_marker)) {
            (None, None) => {}
            (Some(start), Some(end)) if end >= start => complete_blocks += 1,
            _ => {
                return Err(
                    "existing Hermes MCP managed block has missing or out-of-order markers"
                        .to_string(),
                );
            }
        }
    }
    if complete_blocks > 1 {
        return Err("existing Hermes config contains multiple managed MCP blocks".to_string());
    }
    Ok(())
}

const PAIRS: [(&str, &str); 2] = [
    (
        "# codebaseGraph MCP servers start",
        "# codebaseGraph MCP servers end",
    ),
    (
        "# codebaseGraph MCP server start",
        "# codebaseGraph MCP server end",
    ),
];
pub(super) fn find_marked_block(
    existing: &str,
) -> Option<(usize, usize, &'static str, &'static str)> {
    PAIRS.into_iter().find_map(|(start_marker, end_marker)| {
        let start = existing.find(start_marker)?;
        let end = existing.find(end_marker)?;
        Some((start, end, start_marker, end_marker))
    })
}
