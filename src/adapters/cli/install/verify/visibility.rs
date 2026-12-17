use super::*;
pub(in crate::adapters::cli) fn verify_client_visibility(
    client: &str,
    server_name: &str,
    repo_root: Option<&Path>,
    target: Result<&Path, &str>,
) -> serde_json::Value {
    let Some(command) = visibility_command(client) else {
        return json!({"ok": true, "skipped": true, "reason": format!("{client} has no CLI visibility check")});
    };
    let target = match target {
        Ok(path) => path,
        Err(error) => return json!({"ok": false, "error": error}),
    };

    let mut process = match configured(client, target, &command) {
        Ok(process) => process,
        Err(report) => return report,
    };
    process::set_directory(&mut process, repo_root);
    output(process, &command, server_name)
}
fn output(mut process: Command, command: &[String], server_name: &str) -> serde_json::Value {
    match process.output() {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            let found = stdout.contains(server_name) || stderr.contains(server_name);
            json!({
                "ok": output.status.success() && found,
                "command": command,
                "returncode": output.status.code().unwrap_or(1),
                "found": found,
                "stdout": stdout,
                "stderr": stderr,
            })
        }
        Err(error) => json!({"ok": false, "command": command, "error": error.to_string()}),
    }
}
