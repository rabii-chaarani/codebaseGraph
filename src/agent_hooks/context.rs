use super::*;
pub(super) fn run_graph_context(input: &Value, config_path: &Path) -> Result<String, String> {
    let config = read_install_config(config_path)?;
    let root = config_root(config_path, &config)?;

    validate_cwd(input, &root)?;
    let deadline = Instant::now() + HOOK_DEADLINE;
    let prompt = prompt_from_input(input);
    let selector = RepoSelector {
        repo_root: Some(root.clone()),
        config_path: Some(config_path.to_path_buf()),
        ..Default::default()
    };
    let (send, recv) = std::sync::mpsc::sync_channel(1);
    std::thread::Builder::new()
        .spawn(move || {
            let _ = send.send(lookup(root, selector, prompt, deadline));
        })
        .map_err(|error| error.to_string())?;
    recv.recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|_| "agent hook graph lookup exceeded its deadline".to_string())?
}

fn lookup(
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
        "\nUse graph_context with change_impact, dependencies, callgraph, or runtime for deeper analysis.",
    );
    Ok(truncate_chars(&context, MAX_CONTEXT_CHARS))
}
