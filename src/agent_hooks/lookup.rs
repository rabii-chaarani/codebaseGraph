use super::*;
pub(super) fn health(
    session: &McpLoopbackSession,
    root: &Path,
    deadline: Instant,
) -> Result<String, String> {
    let health = call_session_with_budget(
        session,
        root,
        "graph_health",
        json!({"include_structured_content": true, "output_format": "json"}),
        deadline,
    )?;
    let health_text = health_summary(&health);
    let mut context = format!(
        "Repository: {}\nGraph health: {}",
        root.display(),
        health_text
    );
    if let Some(advisory) = freshness_advisory(&health) {
        context.push('\n');
        context.push_str(&advisory);
    }

    Ok(context)
}
pub(super) fn search(
    session: &McpLoopbackSession,
    root: &Path,
    deadline: Instant,
    prompt: &str,
) -> Result<Value, String> {
    call_session_with_budget(
        session,
        root,
        "graph_search",
        json!({
            "query": prompt,
            "layer": "semantic",
            "detail": "slim",
            "context_limit": 1,
            "limit": 5,
            "output_format": "block",
            "include_structured_content": false,
        }),
        deadline,
    )
}
