use super::*;
pub(super) fn lookup(
    root: PathBuf,
    selector: RepoSelector,
    prompt: String,
    deadline: Instant,
) -> Result<String, String> {
    let session = open_session_with_budget(selector, deadline)?;
    let mut context = lookup::health(&session, &root, deadline)?;
    if !prompt.is_empty() {
        let search = lookup::search(&session, &root, deadline, &prompt)?;
        context.push_str("\nSemantic graph search:\n");
        context.push_str(search["text"].as_str().ok_or("missing graph search text")?);
    }
    context.push_str(
        "\nUse graph_change_impact for likely impact or graph_context with change_impact, dependencies, callgraph, or runtime for deeper analysis.",
    );
    Ok(truncate_chars(&context, MAX_CONTEXT_CHARS))
}
