use crate::release_metadata::cargo_version;
use crate::support::run_capture_in;
use crate::support::run_capture_in_with_env;
use crate::support::run_checked_in;
use crate::support::smoke_command;
use crate::support::unique_temp_dir;
use serde_json::json;
use serde_json::Value;
use std::fs;
use std::io::BufReader;
use std::io::{BufRead, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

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
    let temp = unique_temp_dir("k_wiki_smoke")?;
    let bundle = temp.join("bundle");
    let concepts = bundle.join("concepts");
    let site = temp.join("site");
    fs::create_dir_all(&concepts).map_err(|error| error.to_string())?;
    fs::write(
        bundle.join("index.md"),
        "---\nokf_version: \"0.1\"\ntitle: Smoke Bundle\n---\n# Smoke Bundle\n",
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        concepts.join("welcome.md"),
        "---\ntype: guide\ntitle: Welcome\ndescription: Packaged wiki smoke fixture.\ntags: [smoke]\n---\n# Welcome\n\nPackaged wiki smoke.\n",
    )
    .map_err(|error| error.to_string())?;
    let repo_root = temp.join("repo");
    let knowledge_root = repo_root.join("knowledge");
    fs::create_dir_all(&knowledge_root).map_err(|error| error.to_string())?;
    fs::write(
        knowledge_root.join("index.md"),
        "---\nokf_version: \"0.1\"\ntitle: Repo Knowledge\n---\n# Repo Knowledge\n",
    )
    .map_err(|error| error.to_string())?;

    let bundle_text = bundle.to_str().ok_or("invalid bundle path")?;
    let site_text = site.to_str().ok_or("invalid site path")?;
    assert_version_surface(&executable, Path::new("crates/k-wiki/Cargo.toml"), &temp)?;
    run_checked_in(&executable, ["--help"], &temp)?;
    run_checked_in(&executable, ["validate", bundle_text, "--json"], &temp)?;
    run_checked_in(
        &executable,
        ["build", bundle_text, "--out", site_text],
        &temp,
    )?;
    assert_wiki_codex_project_install(&executable, &repo_root, &temp)?;
    if !site.join("index.html").is_file() {
        return Err("wiki artifact smoke did not generate index.html".to_string());
    }
    smoke_wiki_http(&executable, &bundle, &temp)?;
    smoke_wiki_mcp_stdio(&executable, &bundle, &temp)?;
    Ok(())
}

fn smoke_wiki_http(executable: &Path, bundle: &Path, current_dir: &Path) -> Result<(), String> {
    let mut child = smoke_command(executable, current_dir)?
        .args(["serve"])
        .arg(bundle)
        .args(["--host", "127.0.0.1", "--port", "0"])
        .current_dir(current_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to spawn wiki preview: {error}"))?;

    let result = (|| {
        let stderr = child.stderr.take().ok_or("missing wiki preview stderr")?;
        let mut reader = BufReader::new(stderr);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .map_err(|error| format!("failed to read wiki preview address: {error}"))?;
        let address = line
            .trim()
            .strip_prefix("Knowledge Wiki preview: http://")
            .ok_or_else(|| format!("wiki preview did not report its address: {line:?}"))?;

        for path in ["/healthz", "/", "/assets/wiki.css"] {
            let response = wiki_http_get(address, path)?;
            if !response.starts_with("HTTP/1.1 200") {
                return Err(format!(
                    "wiki preview returned a non-success response for {path}: {}",
                    response.lines().next().unwrap_or_default()
                ));
            }
        }
        Ok(())
    })();

    let _ = child.kill();
    let _ = child.wait();
    result
}

fn wiki_http_get(address: &str, path: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect(address)
        .map_err(|error| format!("failed to connect to wiki preview: {error}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .map_err(|error| error.to_string())?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|error| error.to_string())?;
    Ok(response)
}

fn smoke_wiki_mcp_stdio(
    executable: &Path,
    bundle: &Path,
    current_dir: &Path,
) -> Result<(), String> {
    let mut child = smoke_command(executable, current_dir)?
        .arg("mcp")
        .arg(bundle)
        .current_dir(current_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to spawn wiki MCP server: {error}"))?;
    {
        let mut stdin = child.stdin.take().ok_or("missing wiki MCP stdin")?;
        writeln!(
            stdin,
            "{}",
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {"protocolVersion": "2025-11-25"}
            })
        )
        .map_err(|error| error.to_string())?;
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
        )
        .map_err(|error| error.to_string())?;
    }

    let output = child
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "wiki MCP smoke failed with status {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let stdout = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    if !stdout.contains(r#""name":"Knowledge Wiki""#)
        || !stdout.contains(r#""name":"wiki_get_concept""#)
        || !stdout.contains(r#""name":"wiki_populate_page""#)
        || !stdout.contains(r#""name":"wiki_validate""#)
        || !stdout.contains(r#""name":"wiki_check_links""#)
        || !stdout.contains(r#""name":"wiki_build""#)
    {
        return Err("wiki MCP smoke did not advertise the Knowledge Wiki schema".to_string());
    }
    Ok(())
}

fn assert_version_surface(
    executable: &Path,
    manifest: &Path,
    fixture: &Path,
) -> Result<(), String> {
    let expected = cargo_version(manifest)?;
    let output = run_capture_in(executable, ["--version"], fixture)?;
    let stdout = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    let actual = stdout.trim();
    let expected_line = format!("k-wiki {expected}");
    if actual != expected_line {
        return Err(format!(
            "unexpected version output: expected {expected_line:?}, got {actual:?}"
        ));
    }
    Ok(())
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
