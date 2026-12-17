use super::*;
mod config;
mod dry;
mod registration;
mod repeat;
mod setup;
pub(super) use repeat::verify_repeat;
pub(super) fn run(executable: &Path, repo_root: &Path, current_dir: &Path) -> Result<(), String> {
    let home = current_dir.join("isolated-home");
    let codex_home = home.join(".codex");
    let empty_path = current_dir.join("empty-path");
    setup::prepare(current_dir, &codex_home, &empty_path)?;
    let home_text = home.to_string_lossy().to_string();
    let codex_home_text = codex_home.to_string_lossy().to_string();
    let empty_path_text = empty_path.to_string_lossy().to_string();
    let executable_text = executable.to_string_lossy().to_string();
    let environment = [
        ("HOME", home_text.as_str()),
        ("CODEX_HOME", codex_home_text.as_str()),
        ("PATH", empty_path_text.as_str()),
        ("K_WIKI_SERVER_COMMAND", executable_text.as_str()),
    ];
    let expected_path = dry::check(executable, repo_root, current_dir, &environment)?;
    let install_args = args(repo_root)?;
    let installed = run_capture_in_with_env(executable, install_args, current_dir, &environment)?;
    let preserved_as = registration::verify(installed.stdout)?;
    config::verify(&expected_path, &executable_text, &codex_home, &preserved_as)?;
    let repeated = run_capture_in_with_env(executable, install_args, current_dir, &environment)?;
    verify_repeat(repeated.stdout)
}
fn args(repo_root: &Path) -> Result<[&str; 9], String> {
    Ok([
        "mcp",
        "install",
        "--client",
        "codex",
        "--scope",
        "project",
        "--repo-root",
        repo_root.to_str().ok_or("invalid repo root path")?,
        "--verify",
    ])
}
