mod version;
use crate::support::run_capture_in;
use crate::support::run_capture_in_with_env;
use crate::support::run_checked_in;
use serde_json::Value;
use std::fs;
use std::path::Path;

mod cli;
mod fixture;
mod mcp;
mod preview;
#[cfg(test)]
mod tests;
pub(crate) fn smoke_wiki_artifact(executable: &Path) -> Result<(), String> {
    if !executable.exists() {
        return Err(format!("binary does not exist: {}", executable.display()));
    }
    let executable = executable.canonicalize().map_err(|error| {
        format!(
            "failed to resolve wiki binary {}: {error}",
            executable.display()
        )
    })?;

    let temp = fixture::create()?;
    let bundle = temp.join("bundle");
    let site = temp.join("site");
    let repo_root = temp.join("repo");
    cli::run(&executable, &temp, &bundle, &site)?;
    assert_wiki_codex_project_install(&executable, &repo_root, &temp)?;
    if !site.join("index.html").is_file() {
        return Err("wiki artifact smoke did not generate index.html".to_string());
    }
    preview::run(&executable, &bundle, &temp)?;
    mcp::run(&executable, &bundle, &temp)
}
fn assert_wiki_codex_project_install(
    executable: &Path,
    repo_root: &Path,
    current_dir: &Path,
) -> Result<(), String> {
    let home = current_dir.join("isolated-home");
    let codex_home = home.join(".codex");
    let empty_path = current_dir.join("empty-path");
    let legacy_repo = current_dir.join("StructuralFactory");
    let legacy_bundle = legacy_repo.join("knowledge");
    fs::create_dir_all(&codex_home).map_err(|error| error.to_string())?;
    fs::create_dir_all(&empty_path).map_err(|error| error.to_string())?;
    fs::create_dir_all(&legacy_bundle).map_err(|error| error.to_string())?;
    fs::write(
        legacy_bundle.join("index.md"),
        "---\nokf_version: \"0.1\"\ntitle: Legacy Knowledge\n---\n# Legacy Knowledge\n",
    )
    .map_err(|error| error.to_string())?;
    let legacy_bundle = legacy_bundle
        .canonicalize()
        .map_err(|error| format!("failed to canonicalize legacy bundle: {error}"))?;
    fs::write(
        codex_home.join("config.toml"),
        format!(
            "model = \"preserved\"\n\n[mcp_servers.k_wiki]\ncommand = \"legacy-k-wiki\"\nargs = [\"mcp\", {}]\nstartup_timeout_sec = 60\n",
            serde_json::to_string(legacy_bundle.to_string_lossy().as_ref())
                .map_err(|error| error.to_string())?,
        ),
    )
    .map_err(|error| error.to_string())?;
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
    let output = run_capture_in_with_env(
        executable,
        [
            "mcp",
            "install",
            "--client",
            "codex",
            "--scope",
            "project",
            "--repo-root",
            repo_root.to_str().ok_or("invalid repo root path")?,
            "--dry-run",
            "--verify",
        ],
        current_dir,
        &environment,
    )?;
    let stdout = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    let payload: Value = serde_json::from_str(stdout.trim()).map_err(|error| {
        format!("dry-run MCP install did not return valid JSON: {error}; stdout: {stdout}")
    })?;
    let method = payload
        .get("method")
        .and_then(Value::as_str)
        .ok_or("dry-run MCP install did not report method")?;
    if method != "file_adapter" {
        return Err(format!(
            "dry-run MCP install expected method=file_adapter, got {method}"
        ));
    }
    let locality = payload
        .get("target_locality")
        .and_then(Value::as_str)
        .ok_or("dry-run MCP install did not report target_locality")?;
    if locality != "repository_local" {
        return Err(format!(
            "dry-run MCP install expected repository_local locality, got {locality}"
        ));
    }
    let expected_path = repo_root
        .canonicalize()
        .map_err(|error| format!("failed to canonicalize repo root for dry-run smoke: {error}"))?
        .join(".codex/config.toml");
    let reported_path = payload
        .get("path")
        .and_then(Value::as_str)
        .ok_or("dry-run MCP install did not report path")?;
    if Path::new(reported_path) != expected_path {
        return Err(format!(
            "dry-run MCP install expected path {}, got {}",
            expected_path.display(),
            reported_path
        ));
    }
    if payload
        .pointer("/verification/reason")
        .and_then(Value::as_str)
        != Some("dry_run")
    {
        return Err("dry-run MCP install did not report verification as skipped".to_string());
    }

    let install_args = [
        "mcp",
        "install",
        "--client",
        "codex",
        "--scope",
        "project",
        "--repo-root",
        repo_root.to_str().ok_or("invalid repo root path")?,
        "--verify",
    ];
    let installed = run_capture_in_with_env(executable, install_args, current_dir, &environment)?;
    let installed_stdout =
        String::from_utf8(installed.stdout).map_err(|error| error.to_string())?;
    let installed: Value = serde_json::from_str(installed_stdout.trim()).map_err(|error| {
        format!("MCP install did not return valid JSON: {error}; stdout: {installed_stdout}")
    })?;
    if !matches!(
        installed.get("action").and_then(Value::as_str),
        Some("created" | "updated")
    ) || installed
        .pointer("/verification/ok")
        .and_then(Value::as_bool)
        != Some(true)
        || installed
            .pointer("/legacy_cleanup/action")
            .and_then(Value::as_str)
            != Some("renamed")
    {
        return Err(format!(
            "packaged MCP install did not update, verify, and preserve the legacy entry: {installed}"
        ));
    }
    let preserved_as = installed
        .pointer("/legacy_cleanup/preserved_as")
        .and_then(Value::as_str)
        .ok_or("packaged MCP install did not report the preserved legacy name")?;
    if !preserved_as.starts_with("k_wiki_structuralfactory_") {
        return Err(format!("unexpected preserved legacy name: {preserved_as}"));
    }
    let local_config = fs::read_to_string(&expected_path).map_err(|error| error.to_string())?;
    let expected_command = format!(
        "command = {}",
        serde_json::to_string(&executable_text).map_err(|error| error.to_string())?
    );
    if !local_config.contains("[mcp_servers.k_wiki]")
        || !local_config
            .lines()
            .any(|line| line.trim() == expected_command)
    {
        return Err("packaged MCP install did not write the repository-local registration".into());
    }
    let shared_config =
        fs::read_to_string(codex_home.join("config.toml")).map_err(|error| error.to_string())?;
    if !shared_config.contains("model = \"preserved\"")
        || shared_config.contains("[mcp_servers.k_wiki]")
        || !shared_config.contains(&format!("[mcp_servers.{preserved_as}]"))
        || !shared_config.contains("command = \"legacy-k-wiki\"")
    {
        return Err("packaged MCP install did not preserve the shared legacy registration".into());
    }

    let repeated = run_capture_in_with_env(executable, install_args, current_dir, &environment)?;
    let repeated_stdout = String::from_utf8(repeated.stdout).map_err(|error| error.to_string())?;
    let repeated: Value = serde_json::from_str(repeated_stdout.trim()).map_err(|error| {
        format!("repeat MCP install did not return valid JSON: {error}; stdout: {repeated_stdout}")
    })?;
    if repeated.get("action").and_then(Value::as_str) != Some("unchanged")
        || repeated
            .pointer("/verification/ok")
            .and_then(Value::as_bool)
            != Some(true)
    {
        return Err(format!(
            "packaged MCP install was not idempotent: {repeated}"
        ));
    }
    Ok(())
}
