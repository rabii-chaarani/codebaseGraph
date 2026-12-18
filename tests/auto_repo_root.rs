use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

fn bin() -> PathBuf {
    std::env::var_os("CARGO_BIN_EXE_codebase-graph")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_codebase-graph")))
}

fn unique_temp_dir(prefix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn run_cli<I, S>(cwd: &Path, args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    Command::new(bin())
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "command failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn canonical_path(path: impl AsRef<Path>) -> PathBuf {
    path.as_ref().canonicalize().unwrap()
}

fn setup_search_repo(root: &Path) {
    fs::create_dir_all(root).unwrap();
    fs::write(
        root.join("service.py"),
        "class SampleService:\n    def helper(self):\n        return 1\n",
    )
    .unwrap();
    let output = run_cli(
        root,
        [
            "install",
            "--repo-root",
            root.to_str().unwrap(),
            "--mode",
            "full",
            "--mcp-client",
            "none",
            "--instructions-target",
            "skip",
            "--json",
        ],
    );
    assert_success(&output);
}

#[test]
fn graph_commands_auto_detect_installed_repo_root_from_nested_directory() {
    let root = unique_temp_dir("codebase-graph-auto-root-graph");
    let nested = root.join("src").join("cli");
    fs::create_dir_all(&nested).unwrap();
    setup_search_repo(&root);

    let search = run_cli(
        &nested,
        ["codebase-search", "SampleService", "--limit", "1", "--json"],
    );
    assert_success(&search);
    let search_value: serde_json::Value = serde_json::from_slice(&search.stdout).unwrap();
    assert_eq!(search_value["results"][0]["label"], "SampleService");

    let health = run_cli(&nested, ["check-health", "--json"]);
    assert_success(&health);
    let health_value: serde_json::Value = serde_json::from_slice(&health.stdout).unwrap();
    assert_eq!(health_value["ok"], true);
    assert_eq!(
        canonical_path(PathBuf::from(health_value["repo_root"].as_str().unwrap())),
        canonical_path(&root)
    );

    let query = run_cli(
        &nested,
        [
            "graph-query",
            "MATCH (n) WHERE n.path = $path RETURN n.path LIMIT 1",
            "--parameters",
            r#"{"path":"service.py"}"#,
            "--json",
        ],
    );
    assert_success(&query);
    let query_value: serde_json::Value = serde_json::from_slice(&query.stdout).unwrap();
    assert_eq!(query_value["rows"][0][0], "service.py");

    let _ = fs::remove_dir_all(root);
}

#[test]
fn build_and_plan_auto_detect_git_root_from_nested_directory() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let root = unique_temp_dir("codebase-graph-auto-root-build");
    let nested = root.join("src").join("cli");
    fs::create_dir_all(&nested).unwrap();
    fs::write(root.join("service.py"), "def helper():\n    return 1\n").unwrap();
    assert!(Command::new("git")
        .arg("init")
        .current_dir(&root)
        .output()
        .unwrap()
        .status
        .success());

    let build = run_cli(
        &nested,
        ["build", "--mode", "full", "--no-git", "--no-fts", "--json"],
    );
    assert_success(&build);
    assert!(root.join(".codebaseGraph").join("manifest.json").exists());
    assert!(!nested.join(".codebaseGraph").exists());

    fs::write(root.join("new.py"), "def new():\n    return 2\n").unwrap();
    let plan = run_cli(&nested, ["plan", "--no-git", "--json"]);
    assert_success(&plan);
    let plan_value: serde_json::Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert!(plan_value["would_rebuild"]
        .as_array()
        .unwrap()
        .iter()
        .any(|path| path == "new.py"));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn install_auto_detects_git_root_from_nested_directory() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let root = unique_temp_dir("codebase-graph-auto-root-install");
    let nested = root.join("src").join("cli");
    fs::create_dir_all(&nested).unwrap();
    fs::write(root.join("service.py"), "def helper():\n    return 1\n").unwrap();
    assert!(Command::new("git")
        .arg("init")
        .current_dir(&root)
        .output()
        .unwrap()
        .status
        .success());

    let install = run_cli(
        &nested,
        [
            "install",
            "--mode",
            "full",
            "--mcp-client",
            "none",
            "--instructions-target",
            "skip",
            "--no-fts",
            "--json",
        ],
    );
    assert_success(&install);
    let install_value: serde_json::Value = serde_json::from_slice(&install.stdout).unwrap();
    assert_eq!(
        canonical_path(PathBuf::from(install_value["repo_root"].as_str().unwrap())),
        canonical_path(&root)
    );
    assert!(root.join(".codebaseGraph").join("config.json").exists());
    assert!(!nested.join(".codebaseGraph").exists());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn mcp_commands_auto_detect_installed_repo_root_from_nested_directory() {
    let root = unique_temp_dir("codebase-graph-auto-root-mcp");
    let nested = root.join("src").join("cli");
    fs::create_dir_all(&nested).unwrap();
    setup_search_repo(&root);

    let client_config = root.join("client").join("mcp.json");
    let install = run_cli(
        &nested,
        [
            "mcp",
            "install",
            "--client",
            "generic",
            "--client-config-path",
            client_config.to_str().unwrap(),
            "--dry-run",
            "--json",
        ],
    );
    assert_success(&install);
    let install_value: serde_json::Value = serde_json::from_slice(&install.stdout).unwrap();
    assert_eq!(
        canonical_path(PathBuf::from(
            install_value["descriptor"]["repo_root"].as_str().unwrap()
        )),
        canonical_path(&root)
    );

    let mut start = Command::new(bin())
        .args(["mcp", "start"])
        .current_dir(&nested)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let initialize = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {"protocolVersion": "2025-11-25","clientInfo":{"name":"test","version":"1"},"capabilities":{}}
    });
    let request = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "graph_health",
            "arguments": {"include_structured_content": true}
        }
    });
    use std::io::{BufRead, BufReader, Write};
    let mut stdout = BufReader::new(start.stdout.take().unwrap()).lines();
    let stdin = start.stdin.as_mut().unwrap();
    writeln!(stdin, "{initialize}").unwrap();
    let init = stdout.next().unwrap().unwrap();
    writeln!(
        stdin,
        "{}",
        json!({"jsonrpc":"2.0","method":"notifications/initialized"})
    )
    .unwrap();
    writeln!(stdin, "{request}").unwrap();
    let health = stdout.next().unwrap().unwrap();
    assert_success(&start.wait_with_output().unwrap());
    let responses =
        [init, health].map(|line| serde_json::from_str::<serde_json::Value>(&line).unwrap());
    let response = responses
        .iter()
        .find(|response| response["id"] == 2)
        .expect("graph_health response should be present");
    assert_eq!(response["result"]["isError"], false);
    assert_eq!(response["result"]["structuredContent"]["ok"], true);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn retired_mcp_commands_explain_stdio_migration() {
    for command in ["daemon", "http"] {
        let result = std::process::Command::new(bin())
            .args(["mcp", command, "--invalid"])
            .output()
            .unwrap();
        assert!(!result.status.success());
        let message = String::from_utf8_lossy(&result.stderr);
        assert!(
            message.contains("mcp migrate") && message.contains("mcp start"),
            "{message}"
        );
    }
}

#[test]
fn migrate_managed_stdio_is_transactional_and_repeatable() {
    use sha2::{Digest, Sha256};
    let root = unique_temp_dir("mcp-migrate");
    setup_search_repo(&root);
    let root = root.canonicalize().unwrap();
    let path = root.join(".codebaseGraph/config.json");
    let mut config: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let fingerprint = format!("{:x}", Sha256::digest(root.to_string_lossy().as_bytes()));
    let url = "http://127.0.0.1:42789/mcp";
    config["mcp"]["http"] = json!({"url":url,"transport_version":"streamable-http-v1","service_id":format!("io.codebasegraph.mcp.{}",&fingerprint[..16])});
    config["repo_name"] = json!("test");
    config["repo_root"] = json!("..");
    config["extra"] = json!(42);
    fs::write(&path, config.to_string()).unwrap();
    let client = root.join(".mcp.json");
    let codex = root.join(".codex/config.toml");
    fs::create_dir_all(codex.parent().unwrap()).unwrap();
    fs::write(
        &codex,
        format!("[mcp_servers.codebase_graph]\nurl = \"{url}\"\nstartup_timeout_sec = 60\n"),
    )
    .unwrap();
    let mut payload = json!({"mcpServers":{"codebase_graph_test":{"type":"http","url":url},"codebase_graph":{"type":"http","url":"http://127.0.0.1:42420/mcp"},"foreign":{"command":"keep"}}});
    fs::write(&client, payload.to_string()).unwrap();
    let invoke = |args: &[&str]| {
        std::process::Command::new(bin())
            .args(["mcp", "migrate"])
            .args(args)
            .current_dir(&root)
            .env("HOME", &root)
            .env("USERPROFILE", &root)
            .output()
            .unwrap()
    };
    assert_success(&invoke(&["--dry-run"]));
    assert_eq!(fs::read_to_string(&client).unwrap(), payload.to_string());
    assert_eq!(fs::read_to_string(&path).unwrap(), config.to_string());
    payload["mcpServers"]["codebase_graph_test"]["headers"] = json!({"authorization":"custom"});
    fs::write(&client, payload.to_string()).unwrap();
    assert!(!invoke(&[]).status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), config.to_string());
    payload["mcpServers"]["codebase_graph_test"]
        .as_object_mut()
        .unwrap()
        .remove("headers");
    fs::write(&client, payload.to_string()).unwrap();
    let result = invoke(&[]);
    assert_success(&result);
    let migrated: serde_json::Value = serde_json::from_slice(&fs::read(&client).unwrap()).unwrap();
    assert_eq!(
        migrated["mcpServers"]["codebase_graph"],
        payload["mcpServers"]["codebase_graph"]
    );
    assert_eq!(
        migrated["mcpServers"]["foreign"],
        payload["mcpServers"]["foreign"]
    );
    assert_eq!(
        migrated["mcpServers"]["codebase_graph_test"]["args"][1],
        "start"
    );
    let updated: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(updated["extra"], 42);
    assert!(updated["mcp"].get("http").is_none());
    assert!(fs::read_to_string(codex).unwrap().contains("command = "));
    let again = invoke(&[]);
    assert_success(&again);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&again.stdout).unwrap()["action"],
        "unchanged"
    );
    fs::remove_dir_all(root).unwrap();
}
