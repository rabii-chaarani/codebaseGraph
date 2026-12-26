use super::*;
pub(in crate::agent_hooks) fn call_session_with_budget(
    session: &CoordinatorCodebaseGraphApi,
    repo_root: &Path,
    name: &str,
    arguments: Value,
    deadline: Instant,
) -> Result<Value, String> {
    if Instant::now() >= deadline {
        return Err("agent hook graph lookup exceeded its deadline".to_string());
    }
    let output_format = format_for(name);
    let invocation = OperationInvocation {
        repo: RepoSelector {
            repo_root: Some(repo_root.to_path_buf()),
            ..Default::default()
        },
        arguments,
        output_format,
    };
    let context = ExecutionContext {
        deadline: Some(deadline.min(Instant::now() + MAX_HOOK_TIMEOUT)),
        ..Default::default()
    };
    session
        .execute_invocation_with_context(name, &invocation, context)
        .map(|response| response.payload)
        .map_err(|error| error.message)
}
fn format_for(name: &str) -> OutputFormat {
    if name == "health" {
        OutputFormat::Typed
    } else {
        OutputFormat::Block
    }
}
