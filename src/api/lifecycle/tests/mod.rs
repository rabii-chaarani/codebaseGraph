use crate::api::lifecycle::config::select_available_daemon_port;
use crate::api::lifecycle::hooks::persist_agent_hooks_config;
use crate::api::lifecycle::instructions::{instruction_block, upsert_instruction_text};
use crate::api::lifecycle::is_retryable_refresh_failure;
use crate::api::lifecycle::materialization::language_for_path;
use crate::api::lifecycle::mcp::formats::codex::{codex_toml_block, parse_toml_stdio_entry};
use crate::api::lifecycle::mcp::formats::hermes::{hermes_yaml_block_from_entries, yaml_scalar};
use crate::api::lifecycle::mcp::formats::hermes_syntax::parse_hermes_managed_entries;
use crate::api::lifecycle::mcp::formats::model::{descriptor_signature, ManagedStdioEntry};
use crate::api::lifecycle::mcp::formats::render_client_http_config;
use crate::api::lifecycle::mcp::install::{
    install_mcp_endpoint, install_mcp_server, native_client_command,
};
use crate::api::lifecycle::mcp::registry::{
    inspect_mcp_server, remove_mcp_server, rename_mcp_server,
};
use crate::api::lifecycle::mcp::target::resolve_mcp_target;
use crate::api::lifecycle::mcp::types::{
    McpClientInstallOptions, McpClientRemovalOptions, McpClientRenameOptions,
    McpEndpointDescriptor, McpExistingEntryPolicy, McpInstallMode, McpServerDescriptor,
    McpTargetLocality, ResolvedMcpTarget,
};
use crate::api::lifecycle::reinstall::{reinstall_state, run_reinstall_activation_boundary};
#[cfg(unix)]
use crate::api::lifecycle::state::remove_partial_state_tree;
use crate::api::lifecycle::state::GraphStatePaths;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn refresh_failure_classifier_retries_source_changes_and_worker_exit() {
    assert!(is_retryable_refresh_failure(
        r#"{"error":"source_changed","path":"src/lib.rs"}"#
    ));
    assert!(is_retryable_refresh_failure(
        "materialization worker exited with exit status: 1"
    ));
    assert!(is_retryable_refresh_failure("database is locked"));
    assert!(!is_retryable_refresh_failure(
        "invalid refresh configuration"
    ));
}

#[test]
fn mcp_agent_hook_persistence_unions_existing_clients() {
    let repo = TestDir::new("agent-hook-union");
    let config_dir = repo.join(".codebaseGraph");
    fs::create_dir_all(&config_dir).unwrap();
    let config_path = config_dir.join("config.json");
    fs::write(
        &config_path,
        serde_json::to_vec(&json!({
            "schema_version": 3,
            "agent_hooks": {
                "format_version": 1,
                "policy": "advisory",
                "installed_clients": ["claude"]
            }
        }))
        .unwrap(),
    )
    .unwrap();

    persist_agent_hooks_config(&config_path, "codex", "codex", true).unwrap();
    let payload: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(config_path).unwrap()).unwrap();
    assert_eq!(
        payload["agent_hooks"]["installed_clients"],
        json!(["claude", "codex"])
    );
}

struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new(label: &str) -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "codebasegraph-lifecycle-{label}-{}-{unique}",
            process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn join(&self, child: &str) -> PathBuf {
        self.path.join(child)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn dry_run_language_detection_recognizes_webassembly_case_insensitively() {
    assert_eq!(
        language_for_path(Path::new("module.wat")),
        Some("webassembly")
    );
    assert_eq!(
        language_for_path(Path::new("MODULE.WAT")),
        Some("webassembly")
    );
    assert_eq!(language_for_path(Path::new("module.wast")), None);
    assert_eq!(language_for_path(Path::new("module.wasm")), None);
}

fn test_descriptor(repo_root: &Path, name: &str) -> McpServerDescriptor {
    McpServerDescriptor {
        name: name.to_string(),
        command: "codebase-graph".to_string(),
        args: vec![
            "mcp".to_string(),
            "start".to_string(),
            "--config".to_string(),
            repo_root
                .join(".codebaseGraph/config.json")
                .display()
                .to_string(),
        ],
        repo_root: repo_root.to_path_buf(),
        timeout: 60,
        setup_config_path: Some(repo_root.join(".codebaseGraph/config.json")),
        tool_policy: Some("graph_query_read_only".to_string()),
        manual_http_metadata: None,
    }
}

#[test]
fn managed_instruction_block_replaces_stale_guidance_and_preserves_surrounding_text() {
    let existing = "before\n\n<!-- codebaseGraph:start -->\nold semantic-only guidance\n<!-- codebaseGraph:end -->\n\nafter\n";
    let (updated, action) = upsert_instruction_text(
        existing,
        &instruction_block(Path::new("/tmp/repository/.codebaseGraph/config.json")),
        false,
    );

    assert_eq!(action, "updated");
    assert!(updated.contains("before"));
    assert!(updated.contains("after"));
    assert!(!updated.contains("old semantic-only guidance"));
    for expected in [
        "graph_syntax",
        "layer: \"semantic\"",
        "layer: \"syntax\"",
        "layer: \"hybrid\"",
        "node_type: \"SyntaxCapture\"",
        "field_name",
        "child_index",
        "syntax <language>",
        "--layer syntax",
        "--layer hybrid",
        "--node-type SyntaxCapture",
        "agent hooks may inject bounded `graph_health`",
        "hook failures fail open",
        "Automatic hook context is only orientation",
        "`change_impact`",
    ] {
        assert!(updated.contains(expected), "missing {expected}");
    }
}

fn install_options(
    client: &str,
    scope: &str,
    client_config_path: PathBuf,
) -> McpClientInstallOptions {
    McpClientInstallOptions {
        client: client.to_string(),
        scope: scope.to_string(),
        client_config_path: Some(client_config_path),
        dry_run: false,
        install_method: McpInstallMode::FileAdapter,
        existing_entry_policy: McpExistingEntryPolicy::Replace,
        legacy_server_names: Vec::new(),
    }
}

fn http_endpoint() -> McpEndpointDescriptor {
    McpEndpointDescriptor::StreamableHttp {
        url: "http://127.0.0.1:43123/mcp".to_string(),
        headers: BTreeMap::new(),
    }
}

#[test]
fn http_registration_shapes_match_every_loopback_harness() {
    let repo = TestDir::new("http-registration-shapes");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let endpoint = http_endpoint();
    let cases = [
        (
            "codex",
            json!({"url": "http://127.0.0.1:43123/mcp", "http_headers": {}, "startup_timeout_sec": 60}),
        ),
        (
            "claude",
            json!({"type": "http", "url": "http://127.0.0.1:43123/mcp"}),
        ),
        (
            "claude-project",
            json!({"type": "http", "url": "http://127.0.0.1:43123/mcp"}),
        ),
        (
            "github-copilot",
            json!({"type": "http", "url": "http://127.0.0.1:43123/mcp"}),
        ),
        ("lmstudio", json!({"url": "http://127.0.0.1:43123/mcp"})),
        ("hermes", json!({"url": "http://127.0.0.1:43123/mcp"})),
        (
            "openclaw",
            json!({"transport": "streamable-http", "url": "http://127.0.0.1:43123/mcp"}),
        ),
        (
            "generic",
            json!({"type": "http", "url": "http://127.0.0.1:43123/mcp"}),
        ),
    ];
    for (adapter, expected) in cases {
        let rendered =
            render_client_http_config(adapter, None, &descriptor, &endpoint, &[]).unwrap();
        assert_eq!(rendered.entry, expected, "{adapter}");
        assert!(!rendered.text.contains("command"), "{adapter}");
        assert!(rendered.text.contains("http://127.0.0.1:43123/mcp"));
    }
}

#[test]
fn daemon_port_selection_migrates_collisions_but_rejects_unavailable_overrides() {
    let selected = select_available_daemon_port(43_123, None, |candidate| {
        if candidate < 43_126 {
            Err("occupied".to_string())
        } else {
            Ok(())
        }
    })
    .unwrap();
    assert_eq!(selected, 43_126);

    let error = select_available_daemon_port(43_123, Some(43_123), |_| Err("occupied".to_string()))
        .unwrap_err();
    assert!(error.contains("requested MCP daemon port 43123 is unavailable"));
}

#[test]
fn http_registration_migrates_only_the_recognized_stdio_entry() {
    let repo = TestDir::new("http-registration-migration");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let endpoint = http_endpoint();
    let existing = serde_json::to_string_pretty(&json!({
        "mcpServers": {
            "codebase_graph_repo": descriptor.stdio_entry(false, false),
            "unrelated": {"command": "keep", "args": []}
        }
    }))
    .unwrap();
    let migrated =
        render_client_http_config("generic", Some(&existing), &descriptor, &endpoint, &[]).unwrap();
    assert_eq!(migrated.action, "updated");
    assert!(migrated.text.contains("\"unrelated\""));
    assert!(migrated.entry.get("command").is_none());

    let custom = existing.replace("codebase-graph", "custom-server");
    let error = render_client_http_config("generic", Some(&custom), &descriptor, &endpoint, &[])
        .unwrap_err();
    assert!(error.contains("not the recognized managed stdio entry"));
}

#[test]
fn cloud_targets_require_public_https_without_exposing_loopback() {
    let repo = TestDir::new("http-manual-cloud");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    for client in ["copilot-studio", "microsoft-copilot"] {
        let result = install_mcp_endpoint(
            &descriptor,
            &http_endpoint(),
            &McpClientInstallOptions {
                client: client.to_string(),
                scope: "user".to_string(),
                client_config_path: None,
                dry_run: false,
                install_method: McpInstallMode::FileAdapter,
                existing_entry_policy: McpExistingEntryPolicy::Replace,
                legacy_server_names: Vec::new(),
            },
        )
        .unwrap();
        assert_eq!(result["action"], "manual_remote_required");
        assert_eq!(result["payload"]["public_https_required"], true);
        assert!(!result["payload"].to_string().contains("127.0.0.1"));
    }
}

#[test]
fn claude_desktop_path_is_rejected_for_loopback_http() {
    let repo = TestDir::new("claude-desktop-http");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let error = install_mcp_endpoint(
        &descriptor,
        &http_endpoint(),
        &install_options("claude", "user", repo.join("claude_desktop_config.json")),
    )
    .unwrap_err();
    assert!(error.contains("Claude Desktop"));
}

#[test]
fn http_registration_can_be_inspected_renamed_and_removed() {
    let repo = TestDir::new("http-registration-lifecycle");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let config_path = repo.join("mcp.json");
    install_mcp_endpoint(
        &descriptor,
        &http_endpoint(),
        &install_options("generic", "project", config_path.clone()),
    )
    .unwrap();
    let target = ResolvedMcpTarget {
        client: "generic".to_string(),
        scope: "project".to_string(),
        locality: McpTargetLocality::RepositoryLocal,
        path: Some(config_path.clone()),
    };
    let inspected = inspect_mcp_server(&descriptor.name, &target)
        .unwrap()
        .unwrap();
    assert_eq!(inspected.transport, "streamable_http");
    assert_eq!(inspected.url.as_deref(), Some("http://127.0.0.1:43123/mcp"));
    assert!(inspected.command.is_empty());

    let renamed = rename_mcp_server(
        &descriptor.name,
        "codebase_graph_renamed",
        &McpClientRenameOptions {
            target: target.clone(),
            dry_run: false,
        },
    )
    .unwrap();
    assert_eq!(renamed["action"], "renamed");
    assert!(inspect_mcp_server(&descriptor.name, &target)
        .unwrap()
        .is_none());
    assert!(inspect_mcp_server("codebase_graph_renamed", &target)
        .unwrap()
        .is_some());

    let removed = remove_mcp_server(
        "codebase_graph_renamed",
        &McpClientRemovalOptions {
            target: target.clone(),
            dry_run: false,
        },
    )
    .unwrap();
    assert_eq!(removed["action"], "removed");
    assert!(inspect_mcp_server("codebase_graph_renamed", &target)
        .unwrap()
        .is_none());
}

fn hermes_block(name: &str, command: &str, args: &[&str]) -> String {
    let mut lines = vec![
        "# codebaseGraph MCP servers start".to_string(),
        "mcp_servers:".to_string(),
        format!("  {name}:"),
        "    type: stdio".to_string(),
        format!("    command: {}", yaml_scalar(command)),
        "    args:".to_string(),
    ];
    for arg in args {
        lines.push(format!("      - {}", yaml_scalar(arg)));
    }
    lines.push("# codebaseGraph MCP servers end".to_string());
    lines.join("\n") + "\n"
}

#[test]
fn codex_toml_block_round_trips_windows_style_arguments() {
    let descriptor = McpServerDescriptor {
        name: "codebase_graph_repo".to_string(),
        command: r"C:\Program Files\codebase-graph.exe".to_string(),
        args: vec![
            "--config".to_string(),
            r"C:\workspace\.codebaseGraph\config.json".to_string(),
            "value \"quoted\"".to_string(),
        ],
        repo_root: PathBuf::from(r"C:\workspace"),
        timeout: 60,
        setup_config_path: Some(PathBuf::from(r"C:\workspace\.codebaseGraph\config.json")),
        tool_policy: Some("graph_query_read_only".to_string()),
        manual_http_metadata: None,
    };

    let block = codex_toml_block(&descriptor);
    let parsed = parse_toml_stdio_entry(&block).unwrap();

    assert_eq!(parsed, descriptor_signature(&descriptor));
}

#[test]
fn hermes_managed_block_round_trips_windows_style_arguments() {
    let entry = ManagedStdioEntry {
        command: r"C:\Program Files\codebase-graph.exe".to_string(),
        args: vec![
            "--config".to_string(),
            r"C:\workspace\.codebaseGraph\config.json".to_string(),
            "value \"quoted\"".to_string(),
        ],
    };
    let entries = BTreeMap::from([("codebase_graph_repo".to_string(), entry)]);

    let block = hermes_yaml_block_from_entries(&entries);
    let (parsed, previous) = parse_hermes_managed_entries(&block).unwrap();

    assert_eq!(parsed, entries);
    assert_eq!(previous.as_deref(), Some(block.trim_end()));
}

#[test]
fn native_client_commands_preserve_every_server_argument() {
    let descriptor = McpServerDescriptor {
        name: "k_wiki_repository".to_string(),
        command: "k-wiki".to_string(),
        args: vec!["mcp".to_string(), "/workspace/knowledge".to_string()],
        repo_root: PathBuf::from("/workspace"),
        timeout: 60,
        setup_config_path: None,
        tool_policy: None,
        manual_http_metadata: None,
    };

    assert_eq!(
        native_client_command("codex", &descriptor, "local"),
        Some(vec![
            "codex".to_string(),
            "mcp".to_string(),
            "add".to_string(),
            "k_wiki_repository".to_string(),
            "--".to_string(),
            "k-wiki".to_string(),
            "mcp".to_string(),
            "/workspace/knowledge".to_string(),
        ])
    );
}

#[test]
fn resolve_mcp_target_uses_expected_default_locality_and_paths() {
    let repo = TestDir::new("targets-default");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let claude_user_path =
        crate::client_config::default_client_config_path("claude", "user", repo.path()).unwrap();
    let home = claude_user_path.parent().unwrap().to_path_buf();
    let openclaw_home = std::env::var_os("OPENCLAW_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".openclaw"));
    let codex_home = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".codex"));
    let mut cases = vec![
        (
            "claude",
            "project",
            McpTargetLocality::RepositoryLocal,
            Some(repo.join(".mcp.json")),
        ),
        (
            "claude",
            "user",
            McpTargetLocality::Shared,
            Some(claude_user_path.clone()),
        ),
        (
            "claude-project",
            "local",
            McpTargetLocality::RepositoryLocal,
            Some(repo.join(".mcp.json")),
        ),
        (
            "codex",
            "local",
            McpTargetLocality::RepositoryLocal,
            Some(repo.join(".codex/config.toml")),
        ),
        (
            "codex",
            "user",
            McpTargetLocality::Shared,
            Some(codex_home.join("config.toml")),
        ),
        (
            "generic",
            "project",
            McpTargetLocality::RepositoryLocal,
            Some(repo.join(".mcp.json")),
        ),
        (
            "generic",
            "user",
            McpTargetLocality::Shared,
            Some(home.join(".config/mcp/mcp.json")),
        ),
        (
            "github-copilot",
            "local",
            McpTargetLocality::RepositoryLocal,
            Some(repo.join(".vscode/mcp.json")),
        ),
        (
            "hermes",
            "user",
            McpTargetLocality::Shared,
            Some(home.join(".hermes/config.yaml")),
        ),
        (
            "lmstudio",
            "user",
            McpTargetLocality::Shared,
            Some(home.join(".lmstudio/mcp.json")),
        ),
        (
            "openclaw",
            "user",
            McpTargetLocality::Shared,
            Some(openclaw_home.join("mcp.json5")),
        ),
        ("copilot-studio", "user", McpTargetLocality::Manual, None),
        ("microsoft-copilot", "user", McpTargetLocality::Manual, None),
    ];
    cases.extend([
        (
            "claude",
            "local",
            McpTargetLocality::Shared,
            Some(claude_user_path.clone()),
        ),
        (
            "codex",
            "project",
            McpTargetLocality::RepositoryLocal,
            Some(repo.join(".codex/config.toml")),
        ),
        (
            "generic",
            "local",
            McpTargetLocality::Shared,
            Some(home.join(".config/mcp/mcp.json")),
        ),
    ]);
    for scope in ["user", "project"] {
        cases.push((
            "claude-project",
            scope,
            McpTargetLocality::RepositoryLocal,
            Some(repo.join(".mcp.json")),
        ));
        cases.push((
            "github-copilot",
            scope,
            McpTargetLocality::RepositoryLocal,
            Some(repo.join(".vscode/mcp.json")),
        ));
    }
    for scope in ["local", "project"] {
        cases.push((
            "hermes",
            scope,
            McpTargetLocality::Shared,
            Some(home.join(".hermes/config.yaml")),
        ));
        cases.push((
            "lmstudio",
            scope,
            McpTargetLocality::Shared,
            Some(home.join(".lmstudio/mcp.json")),
        ));
        cases.push((
            "openclaw",
            scope,
            McpTargetLocality::Shared,
            Some(openclaw_home.join("mcp.json5")),
        ));
        cases.push(("copilot-studio", scope, McpTargetLocality::Manual, None));
        cases.push(("microsoft-copilot", scope, McpTargetLocality::Manual, None));
    }

    for (client, scope, expected_locality, expected_path) in cases {
        let resolved = resolve_mcp_target(client, scope, &descriptor, None).unwrap();
        assert_eq!(resolved.locality, expected_locality, "{client}:{scope}");
        assert_eq!(resolved.path, expected_path, "{client}:{scope}");
    }
}

#[test]
fn resolve_mcp_target_treats_explicit_paths_inside_repo_as_local_and_outside_as_shared() {
    let repo = TestDir::new("targets-explicit");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let inside = repo.join("configs/inside.json");
    let outside_root = TestDir::new("targets-explicit-outside");
    let outside = outside_root.join("outside.json");
    let escaping = repo.join("missing/../../escaped.json");

    let inside_target =
        resolve_mcp_target("generic", "user", &descriptor, Some(inside.clone())).unwrap();
    let outside_target =
        resolve_mcp_target("generic", "user", &descriptor, Some(outside.clone())).unwrap();
    let escaping_target =
        resolve_mcp_target("generic", "user", &descriptor, Some(escaping)).unwrap();

    assert_eq!(inside_target.locality, McpTargetLocality::RepositoryLocal);
    assert_eq!(inside_target.path, Some(inside));
    assert_eq!(outside_target.locality, McpTargetLocality::Shared);
    assert_eq!(outside_target.path, Some(outside));
    assert_eq!(escaping_target.locality, McpTargetLocality::Shared);
}

#[test]
fn resolve_mcp_target_rejects_aggregate_unknown_and_invalid_scope_targets() {
    let repo = TestDir::new("targets-invalid");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");

    assert!(resolve_mcp_target("all", "local", &descriptor, None).is_err());
    assert!(resolve_mcp_target("unknown", "local", &descriptor, None).is_err());
    assert!(resolve_mcp_target("codex", "workspace", &descriptor, None).is_err());
}

#[test]
fn json_reject_different_leaves_existing_file_byte_identical() {
    let repo = TestDir::new("json-conflict");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let config_path = repo.join("generic.json");
    let original = serde_json::to_string_pretty(&json!({
        "mcpServers": {
            "codebase_graph_repo": {
                "command": "other-binary",
                "args": ["serve"]
            }
        }
    }))
    .unwrap()
        + "\n";
    fs::write(&config_path, &original).unwrap();
    let mut options = install_options("generic", "user", config_path.clone());
    options.existing_entry_policy = McpExistingEntryPolicy::RejectDifferent;

    let error = install_mcp_server(&descriptor, &options).unwrap_err();

    assert!(error.contains("refusing to overwrite existing MCP server"));
    assert_eq!(fs::read(&config_path).unwrap(), original.into_bytes());
}

#[test]
fn registration_rename_preserves_codex_entry_and_rejects_conflicting_destination() {
    let repo = TestDir::new("rename-codex");
    let config_path = repo.join("config.toml");
    fs::write(
            &config_path,
            "model = \"example\"\n\n[mcp_servers.k_wiki]\ncommand = \"k-wiki\"\nargs = [\"mcp\", \"/repo/knowledge\"]\nstartup_timeout_sec = 60\n",
        )
        .unwrap();
    let target = ResolvedMcpTarget {
        client: "codex".to_string(),
        scope: "user".to_string(),
        locality: McpTargetLocality::Shared,
        path: Some(config_path.clone()),
    };
    let inspected = inspect_mcp_server("k_wiki", &target).unwrap().unwrap();
    assert_eq!(inspected.command, "k-wiki");
    assert_eq!(inspected.args, vec!["mcp", "/repo/knowledge"]);
    let renamed = rename_mcp_server(
        "k_wiki",
        "k_wiki_repo_deadbeef",
        &McpClientRenameOptions {
            target: target.clone(),
            dry_run: false,
        },
    )
    .unwrap();
    assert_eq!(renamed["action"], "renamed");
    let text = fs::read_to_string(&config_path).unwrap();
    assert!(text.contains("model = \"example\""));
    assert!(text.contains("[mcp_servers.k_wiki_repo_deadbeef]"));
    assert!(!text.contains("[mcp_servers.k_wiki]"));

    let conflict = format!(
            "{text}\n[mcp_servers.k_wiki]\ncommand = \"other\"\nargs = [\"mcp\", \"/other/knowledge\"]\n"
        );
    fs::write(&config_path, &conflict).unwrap();
    let error = rename_mcp_server(
        "k_wiki",
        "k_wiki_repo_deadbeef",
        &McpClientRenameOptions {
            target,
            dry_run: false,
        },
    )
    .unwrap_err();
    assert!(error.contains("different command or args"));
    assert_eq!(fs::read_to_string(config_path).unwrap(), conflict);
}

#[test]
fn registration_rename_deduplicates_matching_json_destination_atomically() {
    let repo = TestDir::new("rename-json");
    let config_path = repo.join("mcp.json");
    fs::write(
        &config_path,
        serde_json::to_string_pretty(&json!({
            "unrelated": true,
            "mcpServers": {
                "k_wiki": {"command": "k-wiki", "args": ["mcp", "/repo/knowledge"]},
                "k_wiki_repo_deadbeef": {"command": "k-wiki", "args": ["mcp", "/repo/knowledge"]}
            }
        }))
        .unwrap(),
    )
    .unwrap();
    let target = ResolvedMcpTarget {
        client: "generic".to_string(),
        scope: "user".to_string(),
        locality: McpTargetLocality::Shared,
        path: Some(config_path.clone()),
    };
    let renamed = rename_mcp_server(
        "k_wiki",
        "k_wiki_repo_deadbeef",
        &McpClientRenameOptions {
            target,
            dry_run: false,
        },
    )
    .unwrap();
    assert_eq!(renamed["action"], "deduplicated");
    let payload: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(config_path).unwrap()).unwrap();
    assert_eq!(payload["unrelated"], true);
    assert!(payload["mcpServers"]["k_wiki"].is_null());
    assert_eq!(
        payload["mcpServers"]["k_wiki_repo_deadbeef"]["command"],
        "k-wiki"
    );
}

#[test]
fn codex_toml_reject_different_leaves_existing_file_byte_identical() {
    let repo = TestDir::new("codex-conflict");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let config_path = repo.join("config.toml");
    let original = concat!(
        "[mcp_servers.codebase_graph_repo]\n",
        "command = \"other-binary\"\n",
        "args = [\"serve\"]\n",
        "startup_timeout_sec = 60\n",
    );
    fs::write(&config_path, original).unwrap();
    let mut options = install_options("codex", "user", config_path.clone());
    options.existing_entry_policy = McpExistingEntryPolicy::RejectDifferent;

    let error = install_mcp_server(&descriptor, &options).unwrap_err();

    assert!(error.contains("refusing to overwrite existing MCP server"));
    assert_eq!(fs::read(&config_path).unwrap(), original.as_bytes());
}

#[test]
fn hermes_reject_different_leaves_existing_file_byte_identical() {
    let repo = TestDir::new("hermes-conflict");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let config_path = repo.join("config.yaml");
    let original = hermes_block("codebase_graph_repo", "other-binary", &["serve"]);
    fs::write(&config_path, &original).unwrap();
    let mut options = install_options("hermes", "user", config_path.clone());
    options.existing_entry_policy = McpExistingEntryPolicy::RejectDifferent;

    let error = install_mcp_server(&descriptor, &options).unwrap_err();

    assert!(error.contains("refusing to overwrite existing MCP server"));
    assert_eq!(fs::read(&config_path).unwrap(), original.into_bytes());
}

#[test]
fn matching_entries_remain_idempotent_across_json_codex_and_hermes_configs() {
    let repo = TestDir::new("idempotent");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let json_path = repo.join("generic.json");
    let codex_path = repo.join("config.toml");
    let hermes_path = repo.join("config.yaml");

    let json_text = serde_json::to_string_pretty(&json!({
        "mcpServers": {
            "codebase_graph_repo": descriptor.stdio_entry(true, false)
        }
    }))
    .unwrap()
        + "\n";
    let codex_text = codex_toml_block(&descriptor);
    let hermes_text = hermes_block(
        "codebase_graph_repo",
        &descriptor.command,
        &[
            descriptor.args[0].as_str(),
            descriptor.args[1].as_str(),
            descriptor.args[2].as_str(),
            descriptor.args[3].as_str(),
        ],
    );
    fs::write(&json_path, &json_text).unwrap();
    fs::write(&codex_path, &codex_text).unwrap();
    fs::write(&hermes_path, &hermes_text).unwrap();

    let json_result = install_mcp_server(
        &descriptor,
        &install_options("generic", "user", json_path.clone()),
    )
    .unwrap();
    let codex_result = install_mcp_server(
        &descriptor,
        &install_options("codex", "user", codex_path.clone()),
    )
    .unwrap();
    let hermes_result = install_mcp_server(
        &descriptor,
        &install_options("hermes", "user", hermes_path.clone()),
    )
    .unwrap();

    assert_eq!(json_result["action"], "unchanged");
    assert_eq!(codex_result["action"], "unchanged");
    assert_eq!(hermes_result["action"], "unchanged");
    assert_eq!(fs::read(&json_path).unwrap(), json_text.into_bytes());
    assert_eq!(fs::read(&codex_path).unwrap(), codex_text.into_bytes());
    assert_eq!(fs::read(&hermes_path).unwrap(), hermes_text.into_bytes());
}

#[test]
fn install_removes_legacy_k_wiki_entry_in_the_same_file_update() {
    let repo = TestDir::new("legacy-cleanup");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let config_path = repo.join("generic.json");
    fs::write(
        &config_path,
        serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "k_wiki_repository": {
                    "command": "k-wiki",
                    "args": ["mcp", "/workspace/knowledge"]
                },
                "unrelated": {
                    "command": "keep",
                    "args": ["still-here"]
                }
            }
        }))
        .unwrap()
            + "\n",
    )
    .unwrap();
    let mut options = install_options("generic", "user", config_path.clone());
    options.legacy_server_names = vec!["k_wiki_repository".to_string()];

    let payload = install_mcp_server(&descriptor, &options).unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&config_path).unwrap()).unwrap();

    assert_eq!(payload["action"], "updated");
    assert_eq!(payload["legacy_cleanup"]["action"], "removed");
    assert_eq!(
        payload["legacy_cleanup"]["removed"],
        json!(["k_wiki_repository"])
    );
    assert!(saved["mcpServers"].get("k_wiki_repository").is_none());
    assert_eq!(
        saved["mcpServers"]["codebase_graph_repo"]["command"],
        descriptor.command
    );
    assert_eq!(saved["mcpServers"]["unrelated"]["args"][0], "still-here");
}

#[test]
fn hermes_install_migrates_singular_marker_blocks_without_dropping_existing_entries() {
    let repo = TestDir::new("hermes-migrate");
    let descriptor = test_descriptor(repo.path(), "codebase_graph_repo");
    let config_path = repo.join("config.yaml");
    let original = concat!(
        "before\n\n",
        "# codebaseGraph MCP server start\n",
        "mcp_servers:\n",
        "  k_wiki_repository:\n",
        "    type: stdio\n",
        "    command: \"k-wiki\"\n",
        "    args:\n",
        "      - \"mcp\"\n",
        "      - \"/workspace/knowledge\"\n",
        "# codebaseGraph MCP server end\n\n",
        "after\n"
    );
    fs::write(&config_path, original).unwrap();

    let payload = install_mcp_server(
        &descriptor,
        &install_options("hermes", "user", config_path.clone()),
    )
    .unwrap();
    let updated = fs::read_to_string(&config_path).unwrap();

    assert_eq!(payload["action"], "updated");
    assert!(updated.contains("# codebaseGraph MCP servers start"));
    assert!(updated.contains("# codebaseGraph MCP servers end"));
    assert!(!updated.contains("# codebaseGraph MCP server start"));
    assert!(!updated.contains("# codebaseGraph MCP server end"));
    assert!(updated.contains("  k_wiki_repository:"));
    assert!(updated.contains("  codebase_graph_repo:"));
    assert!(updated.contains("before"));
    assert!(updated.contains("after"));
}

#[test]
fn remove_mcp_server_dry_run_reports_previous_without_writing_and_write_removes_entry() {
    let repo = TestDir::new("remove");
    let config_path = repo.join("generic.json");
    fs::write(
        &config_path,
        serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "codebase_graph_repo": {
                    "command": "codebase-graph",
                    "args": ["mcp", "start"]
                },
                "unrelated": {
                    "command": "keep",
                    "args": ["present"]
                }
            }
        }))
        .unwrap()
            + "\n",
    )
    .unwrap();
    let target = ResolvedMcpTarget {
        client: "generic".to_string(),
        scope: "project".to_string(),
        locality: McpTargetLocality::RepositoryLocal,
        path: Some(config_path.clone()),
    };
    let before = fs::read(&config_path).unwrap();

    let dry_run = remove_mcp_server(
        "codebase_graph_repo",
        &McpClientRemovalOptions {
            target: target.clone(),
            dry_run: true,
        },
    )
    .unwrap();
    let after_dry_run = fs::read(&config_path).unwrap();
    let written = remove_mcp_server(
        "codebase_graph_repo",
        &McpClientRemovalOptions {
            target,
            dry_run: false,
        },
    )
    .unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&config_path).unwrap()).unwrap();

    assert_eq!(dry_run["action"], "dry_run");
    assert_eq!(dry_run["previous"]["command"], "codebase-graph");
    assert_eq!(before, after_dry_run);
    assert_eq!(written["action"], "removed");
    assert!(saved["mcpServers"].get("codebase_graph_repo").is_none());
    assert_eq!(saved["mcpServers"]["unrelated"]["args"][0], "present");
}

#[test]
fn reinstall_activation_boundary_restores_backup_on_activation_failure() {
    let repo = TestDir::new("reinstall-restore-on-activation-failure");
    let repo_root = repo.path().to_path_buf();
    let state_dir = repo_root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).unwrap();
    fs::write(state_dir.join("legacy.txt"), "legacy").unwrap();
    let paths = GraphStatePaths::derive(&repo_root);
    let state = reinstall_state(&repo_root, &paths, false).unwrap();
    let backup_path = state.backup_path.clone().unwrap();

    let error = run_reinstall_activation_boundary(
        &repo_root,
        &paths,
        state.backup_path.as_deref(),
        || Err("activation failed".to_string()),
        Ok,
    )
    .unwrap_err();

    assert_eq!(error, "activation failed");
    assert!(state_dir.exists());
    assert_eq!(
        fs::read_to_string(state_dir.join("legacy.txt")).unwrap(),
        "legacy"
    );
    assert!(!backup_path.exists());
}

#[test]
fn reinstall_activation_boundary_keeps_new_state_on_post_activation_failure() {
    let repo = TestDir::new("reinstall-post-activation-failure");
    let repo_root = repo.path().to_path_buf();
    let state_dir = repo_root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).unwrap();
    fs::write(state_dir.join("legacy.txt"), "legacy").unwrap();
    let paths = GraphStatePaths::derive(&repo_root);
    let state = reinstall_state(&repo_root, &paths, false).unwrap();
    let backup_path = state.backup_path.clone().unwrap();

    let error = run_reinstall_activation_boundary(
        &repo_root,
        &paths,
        state.backup_path.as_deref(),
        || {
            fs::create_dir_all(&state_dir).unwrap();
            fs::write(state_dir.join("new.txt"), "new").unwrap();
            Ok(json!({"ok": true}))
        },
        |payload| {
            assert!(!backup_path.exists());
            assert_eq!(
                fs::read_to_string(state_dir.join("new.txt")).unwrap(),
                "new"
            );
            Err(format!("post activation failed: {payload}"))
        },
    )
    .unwrap_err();

    assert!(error.starts_with("post activation failed:"));
    assert!(state_dir.exists());
    assert_eq!(
        fs::read_to_string(state_dir.join("new.txt")).unwrap(),
        "new"
    );
    assert!(!state_dir.join("legacy.txt").exists());
    assert!(!backup_path.exists());
}

#[test]
fn remove_partial_state_tree_rejects_symlinks() {
    #[cfg(unix)]
    {
        let repo = TestDir::new("reinstall-remove-symlink");
        let repo_root = repo.path().to_path_buf();
        let state_dir = repo_root.join(".codebaseGraph");
        let outside = repo.join("outside.txt");
        fs::create_dir_all(&state_dir).unwrap();
        fs::write(&outside, "outside").unwrap();
        std::os::unix::fs::symlink(&outside, state_dir.join("linked.txt")).unwrap();

        let error = remove_partial_state_tree(&repo_root, &state_dir).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert!(state_dir.exists());
    }
}
