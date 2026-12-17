use super::*;
pub(super) fn run_graph_context(input: &Value, config_path: &Path) -> Result<String, String> {
    let config = read_install_config(config_path)?;
    let root = config_root(config_path, &config)?;

    validate_cwd(input, &root)?;
    let endpoint = config
        .mcp
        .as_ref()
        .and_then(|mcp| mcp.http.as_ref())
        .map(|http| http.url.clone())
        .filter(|url| !url.is_empty())
        .ok_or_else(|| {
            "setup config does not contain the managed loopback MCP endpoint".to_string()
        })?;
    let fingerprint = repository_fingerprint(&root);
    let deadline = Instant::now() + HOOK_DEADLINE;
    let session = open_session_with_budget(&endpoint, &fingerprint, deadline)?;

    let mut context = lookup::health(&session, &root, deadline)?;
    let prompt = prompt_from_input(input);
    if !prompt.is_empty() {
        let search = lookup::search(&session, &root, deadline, &prompt)?;
        context.push_str("\nSemantic graph search:\n");
        context.push_str(&value_text(&search));
    }
    context.push_str(
        "\nUse graph_context with change_impact, dependencies, callgraph, or runtime for deeper analysis.",
    );
    Ok(truncate_chars(&context, MAX_CONTEXT_CHARS))
}
