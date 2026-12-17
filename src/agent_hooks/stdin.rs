use super::*;
pub(crate) fn read_bounded_stdin<R: Read>(reader: &mut R) -> Result<String, String> {
    let mut bytes = Vec::new();
    reader
        .take((MAX_STDIN_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > MAX_STDIN_BYTES {
        return Err("agent hook input exceeded the 1 MiB bound".to_string());
    }
    String::from_utf8(bytes).map_err(|error| format!("agent hook input was not UTF-8: {error}"))
}

pub(crate) fn run_agent_hook_json(
    client: AgentHookClient,
    config_path: &Path,
    input: &str,
) -> Value {
    let parsed = match serde_json::from_str::<Value>(input) {
        Ok(value) => value,
        Err(error) => {
            return hook_fallback(
                client,
                HookEvent::UserPromptSubmit,
                format!("malformed hook input: {error}"),
            )
        }
    };
    run_agent_hook(client, config_path, &parsed)
}

pub(crate) fn run_agent_hook_stdin<W: Write>(
    client: AgentHookClient,
    config_path: &Path,
    stdin: &mut impl Read,
    stdout: &mut W,
) -> Result<(), String> {
    let response = match read_bounded_stdin(stdin) {
        Ok(input) => run_agent_hook_json(client, config_path, &input),
        Err(error) => hook_fallback(client, HookEvent::UserPromptSubmit, error),
    };
    serde_json::to_writer(&mut *stdout, &response).map_err(|error| error.to_string())?;
    writeln!(stdout).map_err(|error| error.to_string())
}
