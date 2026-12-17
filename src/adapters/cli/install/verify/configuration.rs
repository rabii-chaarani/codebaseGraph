use super::*;
pub(super) fn configured(
    client: &str,
    target: &Path,
    command: &[String],
) -> Result<Command, serde_json::Value> {
    let executable = match crate::client_process::discover(&command[0]) {
        Ok(Some(executable)) => executable,
        Ok(None) => {
            return Err(
                json!({"ok": true, "skipped": true, "reason": format!("{} executable not found", command[0])}),
            )
        }
        Err(error) => return Err(json!({"ok": false, "command": command, "error": error})),
    };
    let mut process = match executable.command(&command[1..]) {
        Ok(process) => process,
        Err(error) => return Err(json!({"ok": false, "command": command, "error": error})),
    };
    match crate::client_config::configure_command(&mut process, client, target) {
        Ok(true) => {}
        Ok(false) => {
            return Err(
                json!({"ok": true, "skipped": true, "reason": "client CLI cannot inspect the selected configuration file", "path": target}),
            )
        }
        Err(error) => return Err(json!({"ok": false, "command": command, "error": error})),
    }
    Ok(process)
}
