use super::*;
pub(super) fn run(command: &[String], payload: &str) -> std::io::Result<std::process::Output> {
    let mut process = Command::new(&command[0])
        .args(&command[1..])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = process.stdin.take() {
        stdin.write_all(payload.as_bytes())?;
    }
    process.wait_with_output()
}

pub(super) fn set_directory(process: &mut Command, repo_root: Option<&Path>) {
    #[cfg(windows)]
    if let Some(root) = repo_root {
        if process.get_current_dir().is_none() {
            process.current_dir(root);
        }
    }
    #[cfg(not(windows))]
    let _ = (process, repo_root);
}
