use crate::support::run_capture_in;
use crate::support::run_checked_in;
use crate::support::sha256_file;
use crate::support::smoke_command;
use crate::support::unique_temp_dir;
use serde_json::json;
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;

pub(crate) fn smoke_artifact(executable: &Path) -> Result<(), String> {
    if !executable.exists() {
        return Err(format!("binary does not exist: {}", executable.display()));
    }
    let executable = executable
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let temp = unique_temp_dir("codebase_graph_smoke")?;
    fs::create_dir_all(temp.join("sample")).map_err(|error| error.to_string())?;
    fs::write(
        temp.join("sample/service.py"),
        "def helper():\n    return 1\n",
    )
    .map_err(|error| error.to_string())?;

    run_checked_in(&executable, ["--help"], &temp)?;
    let schema = run_capture_in(&executable, ["schema", "--json"], &temp)?;
    serde_json::from_slice::<Value>(&schema.stdout)
        .map_err(|error| format!("schema did not emit JSON: {error}"))?;
    run_checked_in(
        &executable,
        [
            "install",
            "--repo-root",
            temp.join("sample").to_str().ok_or("invalid temp path")?,
            "--mcp-client",
            "none",
            "--instructions-target",
            "skip",
            "--dry-run",
            "--json",
        ],
        &temp,
    )?;
    run_checked_in(
        &executable,
        [
            "install",
            "--repo-root",
            temp.join("sample").to_str().ok_or("invalid temp path")?,
            "--mcp-client",
            "none",
            "--instructions-target",
            "skip",
            "--json",
        ],
        &temp,
    )?;
    run_checked_in(
        &executable,
        [
            "check-health",
            "--repo-root",
            temp.join("sample").to_str().ok_or("invalid temp path")?,
            "--json",
        ],
        &temp,
    )?;
    run_checked_in(
        &executable,
        [
            "codebase-search",
            "helper",
            "--repo-root",
            temp.join("sample").to_str().ok_or("invalid temp path")?,
            "--no-refresh",
        ],
        &temp,
    )?;
    if cfg!(target_os = "macos") {
        verify_bundled_extension_smoke(&executable, &temp)?;
    }
    smoke_mcp_stdio(&executable, &temp.join("sample"), &temp)?;
    Ok(())
}

fn verify_bundled_extension_smoke(executable: &Path, fixture: &Path) -> Result<(), String> {
    let sample = fixture.join("sample");
    let database = fixture.join("extension-smoke.ldb");
    let manifest = fixture.join("extension-manifest.json");
    run_checked_in(
        executable,
        [
            "build",
            "--repo-root",
            sample.to_str().ok_or("invalid sample path")?,
            "--db",
            database.to_str().ok_or("invalid database path")?,
            "--manifest",
            manifest.to_str().ok_or("invalid manifest path")?,
            "--no-git",
            "--json",
        ],
        fixture,
    )?;
    let search = run_capture_in(
        executable,
        [
            "codebase-search",
            "helper",
            "--repo-root",
            sample.to_str().ok_or("invalid sample path")?,
            "--db",
            database.to_str().ok_or("invalid database path")?,
            "--manifest",
            manifest.to_str().ok_or("invalid manifest path")?,
            "--no-refresh",
            "--json",
        ],
        fixture,
    )?;
    let search: Value =
        serde_json::from_slice(&search.stdout).map_err(|error| error.to_string())?;
    if search["results"].as_array().is_none_or(Vec::is_empty) {
        return Err("installed graph search did not find the smoke fixture".into());
    }

    // A legacy manifest selects Ladybug FTS rather than the current sidecar backend.
    let mut legacy: Value =
        serde_json::from_slice(&fs::read(&manifest).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string())?;
    legacy["search_backend"] = Value::Null;
    let legacy_manifest = fixture.join("legacy-extension-manifest.json");
    fs::write(
        &legacy_manifest,
        serde_json::to_vec(&legacy).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    run_checked_in(
        executable,
        [
            "codebase-search",
            "helper",
            "--repo-root",
            sample.to_str().ok_or("invalid sample path")?,
            "--db",
            database.to_str().ok_or("invalid database path")?,
            "--manifest",
            legacy_manifest
                .to_str()
                .ok_or("invalid legacy manifest path")?,
            "--no-refresh",
            "--json",
        ],
        fixture,
    )?;
    let cache = fixture.join("smoke-home/.lbdb/extension/0.19.0/osx_arm64");
    for (extension, digest) in [
        (
            "json",
            "e6482a025de31d662ee4b32a39c991706b8cc3c2ec49673ef5d8ce45cc23ce7a",
        ),
        (
            "fts",
            "83ae4be9fa718577ca971f27ff890b3aea5789c9dd908784e28f52917febbfdb",
        ),
    ] {
        let path = cache
            .join(extension)
            .join(format!("lib{extension}.lbug_extension"));
        if sha256_file(&path)? != digest {
            return Err(format!(
                "installed smoke did not seed the official {extension} bytes"
            ));
        }
    }
    Ok(())
}

fn smoke_mcp_stdio(executable: &Path, repo_root: &Path, fixture: &Path) -> Result<(), String> {
    let mut child = smoke_command(executable, fixture)?
        .args(["mcp", "start", "--repo-root"])
        .arg(repo_root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to spawn MCP server: {error}"))?;
    let write_result = (|| {
        let mut stdin = child.stdin.take().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::BrokenPipe, "missing MCP stdin")
        })?;
        let initialize = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "xtask-smoke", "version": "0"}
            }
        });
        writeln!(stdin, "{initialize}")?;
        let tools = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}});
        writeln!(stdin, "{tools}")?;
        Ok::<(), std::io::Error>(())
    })();
    if let Err(error) = write_result {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("failed to write MCP smoke requests: {error}"));
    }

    let output = child
        .wait_with_output()
        .map_err(|error| format!("failed to collect MCP smoke output: {error}"))?;
    validate_mcp_smoke_output(&output)
}

pub(crate) fn validate_mcp_smoke_output(output: &std::process::Output) -> Result<(), String> {
    if !output.status.success() {
        return Err(format!(
            "MCP stdio smoke child exited with status {}\nstdout:\n{}\nstderr:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let stdout = std::str::from_utf8(&output.stdout).map_err(|error| {
        format!(
            "MCP stdio smoke stdout is not valid UTF-8: {error}; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })?;
    let mut seen_ids = Vec::new();
    let mut initialize_result = None;
    let mut tools_result = None;

    for (index, line) in stdout.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let message: Value = serde_json::from_str(line).map_err(|error| {
            format!(
                "MCP stdio smoke received malformed JSON on stdout line {}: {error}; stdout: {stdout:?}; stderr: {}",
                index + 1,
                String::from_utf8_lossy(&output.stderr)
            )
        })?;
        let Some(object) = message.as_object() else {
            return Err(format!(
                "MCP stdio smoke stdout line {} is not a JSON-RPC object: {message}; stderr: {}",
                index + 1,
                String::from_utf8_lossy(&output.stderr)
            ));
        };
        if object.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
            return Err(format!(
                "MCP stdio smoke stdout line {} is not a JSON-RPC 2.0 message: {message}",
                index + 1
            ));
        }
        let Some(id) = object.get("id") else {
            let valid_params = object
                .get("params")
                .is_none_or(|params| params.is_object() || params.is_array());
            if object
                .get("method")
                .and_then(Value::as_str)
                .is_some_and(|method| !method.is_empty())
                && valid_params
                && !object.contains_key("error")
                && !object.contains_key("result")
            {
                continue;
            }
            return Err(format!(
                "MCP stdio smoke stdout line {} is not a valid JSON-RPC notification: {message}",
                index + 1
            ));
        };
        if object.contains_key("method") || object.contains_key("params") {
            return Err(format!(
                "MCP stdio smoke response {id} contains request fields: {message}"
            ));
        }
        if !(id.is_number() || id.is_string()) {
            return Err(format!(
                "MCP stdio smoke response id is not a string or number: {id}"
            ));
        }
        if id.as_i64() == Some(1) || id.as_i64() == Some(2) {
            if seen_ids.iter().any(|seen| seen == id) {
                return Err(format!(
                    "MCP stdio smoke received duplicate response id {id}"
                ));
            }
            seen_ids.push(id.clone());
        }
        if object.contains_key("error") {
            return Err(format!(
                "MCP stdio smoke response {id} contains an error: {message}"
            ));
        }
        let Some(result) = object.get("result").and_then(Value::as_object) else {
            return Err(format!(
                "MCP stdio smoke response {id} has no object result: {message}"
            ));
        };
        match id {
            Value::Number(number) if number.as_i64() == Some(1) => {
                if !result.get("protocolVersion").is_some_and(Value::is_string)
                    || !result.get("capabilities").is_some_and(Value::is_object)
                    || !result.get("serverInfo").is_some_and(Value::is_object)
                {
                    return Err(format!(
                        "MCP initialize response is missing protocolVersion, capabilities, or serverInfo: {message}"
                    ));
                }
                initialize_result = Some(());
            }
            Value::Number(number) if number.as_i64() == Some(2) => {
                let has_graph_search =
                    result
                        .get("tools")
                        .and_then(Value::as_array)
                        .is_some_and(|tools| {
                            tools.iter().any(|tool| {
                                tool.as_object()
                                    .and_then(|tool| tool.get("name"))
                                    .and_then(Value::as_str)
                                    == Some("graph_search")
                            })
                        });
                if !has_graph_search {
                    return Err(format!(
                        "MCP tools/list response does not contain a graph_search tool: {message}"
                    ));
                }
                tools_result = Some(());
            }
            _ => {
                return Err(format!(
                    "MCP stdio smoke received unexpected response id {id}: {message}"
                ));
            }
        }
    }

    if initialize_result.is_none() {
        return Err(format!(
            "MCP stdio smoke did not receive initialize response id 1; stdout: {stdout:?}; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    if tools_result.is_none() {
        return Err(format!(
            "MCP stdio smoke did not receive tools/list response id 2; stdout: {stdout:?}; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}
