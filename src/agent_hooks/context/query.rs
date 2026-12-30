use super::*;
pub(super) fn lookup(
    root: PathBuf,
    selector: RepoSelector,
    prompt: String,
    deadline: Instant,
) -> Result<String, String> {
    let session = open_session_with_budget(selector, deadline)?;
    let mut context = lookup::health(&session, &root, deadline)?;
    let syntax = crate::api::syntax_v6();
    let (heading, guidance) = if syntax {
        (
            "\nSyntax search:\n",
            "\nUse graph_context to navigate syntax nodes or graph_query to match Tree-sitter patterns.",
        )
    } else {
        (
            "\nSemantic graph search:\n",
            "\nUse graph_change_impact for likely impact or graph_context with change_impact, dependencies, callgraph, or runtime for deeper analysis.",
        )
    };
    if !prompt.is_empty() {
        let search = lookup::search(&session, &root, deadline, &prompt, syntax)?;
        context.push_str(heading);
        context.push_str(search["text"].as_str().ok_or("missing graph search text")?);
    }
    context.push_str(guidance);
    Ok(truncate_chars(&context, MAX_CONTEXT_CHARS))
}
