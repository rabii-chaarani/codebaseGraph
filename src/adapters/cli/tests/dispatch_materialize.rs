use super::*;

fn assert_retired_semantic_options_absent(help: &str) {
    assert!(!help.contains("--no-semantic-enrichment"));
    assert!(!help.contains("--semantic-provider-mode"));
    assert!(!help.contains("local_only only"));
    assert!(!help.contains("Semantic provider mode"));
}

#[test]
fn prints_top_level_help() {
    let mut output = Vec::new();
    run(["--help"], &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("codebase-graph native CLI"));
    assert!(text.contains("build"));
    assert!(text.contains("reinstall"));
}

#[test]
fn prints_top_level_help_without_args() {
    let mut output = Vec::new();
    run(std::iter::empty::<&str>(), &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("codebase-graph native CLI"));
    assert!(text.contains("mcp"));
}

#[test]
fn old_command_names_are_rejected() {
    for command in [
        "setup",
        "materialize",
        "graph-health",
        "graph-schema",
        "graph-query-helpers",
        "graph-architecture-queries",
        "graph-search",
        "search",
        "graph-context",
        "context",
    ] {
        let error = run([command], &mut Vec::new()).unwrap_err();
        assert!(error.contains("unknown command"), "{command}: {error}");
    }
    let error = run(["mcp", "serve"], &mut Vec::new()).unwrap_err();
    assert!(error.contains("unknown mcp command"));
}

#[test]
fn materialize_help_is_product_command_help() {
    let mut output = Vec::new();
    run(["build", "--help"], &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("codebase-graph build"));
    assert!(!text.contains("--native-request"));
    assert!(text.contains(
        "--parallel                Parse independent files concurrently; default behavior"
    ));
    assert!(text.contains(
        "--single-thread           Disable concurrent parsing and build partitions serially"
    ));
    assert_retired_semantic_options_absent(&text);
}

#[test]
fn watch_help_documents_parallel_default_and_opt_out() {
    let mut output = Vec::new();
    run(["watch", "--help"], &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("codebase-graph watch"));
    assert!(text.contains(
        "--parallel                Parse independent files concurrently; default behavior"
    ));
    assert!(text.contains(
        "--single-thread           Disable concurrent parsing and build partitions serially"
    ));
    assert_retired_semantic_options_absent(&text);
}

#[test]
fn setup_help_is_product_command_help() {
    let mut output = Vec::new();
    run(["install", "--help"], &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("codebase-graph install"));
    assert!(text.contains("codebase-graph install [--mode full|changed]"));
    assert!(text.contains(
        "--repo-root <path>          Repository root override; auto-detected when omitted"
    ));
    assert!(!text.contains("codebase-graph install [--repo-root <path>]"));
    assert!(text.contains("--mcp-client"));
    assert_retired_semantic_options_absent(&text);
}

#[test]
fn reinstall_help_is_product_command_help() {
    let mut output = Vec::new();
    run(["reinstall", "--help"], &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("codebase-graph reinstall"));
    assert!(text.contains("Remove existing graph state and run install again"));
    assert!(text.contains("--mcp-client"));
    assert_retired_semantic_options_absent(&text);
}

#[test]
fn retired_semantic_options_are_rejected_by_each_affected_parser() {
    for command in ["build", "plan", "watch", "install", "reinstall"] {
        for args in [
            vec![command, "--no-semantic-enrichment"],
            vec![command, "--semantic-provider-mode", "local_only"],
        ] {
            let error = run(args, &mut Vec::new()).unwrap_err();
            assert!(
                error.contains(&format!("unknown {command} option:")),
                "{command}: {error}"
            );
        }
    }
}

#[test]
fn retired_semantic_options_are_absent_from_all_materialization_help() {
    for command in ["build", "plan", "watch", "install", "reinstall"] {
        let mut output = Vec::new();
        run([command, "--help"], &mut output).unwrap();
        assert_retired_semantic_options_absent(&String::from_utf8(output).unwrap());
    }
}

#[test]
fn materialize_defaults_to_parallel_builds() {
    let options = MaterializeOptions::parse(&[]).unwrap();

    assert!(options.input.parallel);
}

#[test]
fn materialize_single_thread_disables_parallel_builds() {
    let options = MaterializeOptions::parse(&["--single-thread".to_string()]).unwrap();

    assert!(!options.input.parallel);
}

#[test]
fn materialize_parallel_flag_is_accepted_as_no_op() {
    let options = MaterializeOptions::parse(&["--parallel".to_string()]).unwrap();

    assert!(options.input.parallel);
}

#[test]
fn setup_defaults_repo_root_to_auto_detection() {
    let args = Vec::new();
    let options = SetupOptions::parse(&args).unwrap();

    assert_eq!(options.repo_root, None);
    assert_eq!(options.agent_hooks, "auto");
}

#[test]
fn setup_parses_agent_hook_selection() {
    let options =
        SetupOptions::parse(&["--agent-hooks".to_string(), "github-copilot".to_string()]).unwrap();

    assert_eq!(options.agent_hooks, "github-copilot");
    assert!(SetupOptions::parse(&["--agent-hooks".to_string(), "invalid".to_string()]).is_err());
}

#[test]
fn setup_rejects_removed_transport_flags() {
    for flag in ["--mcp-transport", "--mcp-daemon-port"] {
        let args = [flag.to_string(), "stdio".to_string()];
        assert!(SetupOptions::parse(&args).unwrap_err().contains("stdio"));
        assert!(
            crate::adapters::cli::install::McpInstallOptions::parse(&args)
                .unwrap_err()
                .contains("stdio")
        );
    }
}

#[test]
fn materialize_rejects_native_requests_without_touching_destinations() {
    let root = unique_temp_dir("retired-native");
    fs::create_dir_all(&root).unwrap();
    let request = root.join("request.json");
    fs::write(
        &request,
        json!({"source_root":root,"db_path":root.join("graph.ldb")}).to_string(),
    )
    .unwrap();
    let error = run(
        ["build", "--native-request", request.to_str().unwrap()],
        &mut Vec::new(),
    )
    .unwrap_err();
    assert!(error.contains("--native-request"));
    assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn materialize_python_source_root_without_python_request() {
    let root = python_service("codebase-graph-rust-source-root");
    assert_materializes_language(&root, "service.py", "python");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn materialize_css_source_root_without_profiles() {
    let root = unique_temp_dir("codebase-graph-css-source-root");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("styles.css"),
        ".card { color: red; width: calc(100% - 1rem); }\n",
    )
    .unwrap();
    assert_materializes_language(&root, "styles.css", "css");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn materialize_typescript_and_tsx_source_root_without_profiles() {
    let root = unique_temp_dir("codebase-graph-ts-source-root");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("service.ts"),
        "export function helper(): number { return 1; }\n",
    )
    .unwrap();
    fs::write(
        root.join("component.tsx"),
        "export function Card() { return <section>Hello</section>; }\n",
    )
    .unwrap();
    assert_materializes_languages(
        &root,
        &[("service.ts", "typescript"), ("component.tsx", "tsx")],
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn materialize_javascript_source_root_without_profiles() {
    let root = unique_temp_dir("codebase-graph-js-source-root");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("component.jsx"),
        "export function Card() { return <section>Hello</section>; }\n",
    )
    .unwrap();
    assert_materializes_language(&root, "component.jsx", "javascript");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn materialize_html_source_root_without_profiles() {
    let root = unique_temp_dir("codebase-graph-html-source-root");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("index.html"),
        "<!doctype html><html><body><main>Welcome</main></body></html>\n",
    )
    .unwrap();
    assert_materializes_language(&root, "index.html", "html");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn materialize_webassembly_source_root_without_profiles() {
    let root = unique_temp_dir("codebase-graph-webassembly-source-root");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("math.wat"),
        "(module $math (func $add (param i32 i32) (result i32) local.get 0 local.get 1 i32.add))\n",
    )
    .unwrap();
    assert_materializes_language(&root, "math.wat", "webassembly");
    let _ = fs::remove_dir_all(root);
}

fn assert_materializes_language(root: &Path, path: &str, language: &str) {
    assert_materializes_languages(root, &[(path, language)]);
}

fn assert_materializes_languages(root: &Path, expected: &[(&str, &str)]) {
    let value = run_json(&[
        "build",
        "--source-root",
        root.to_str().unwrap(),
        "--mode",
        "full",
    ]);
    assert_eq!(value["database_written"], false);
    assert_eq!(value["storage_format"], "syntax-v6");
    assert_eq!(value["skipped"], false);
    let store = root.join(".codebaseGraph/syntax-v6");
    let snapshot = crate::api::SyntaxSnapshot::open(&store).unwrap();
    for &(path, language) in expected {
        assert_eq!(snapshot.identity(path).unwrap().1, language);
        assert!(!snapshot.tree(path).unwrap().tree.nodes.is_empty());
    }
}

#[test]
fn plan_lists_rebuild_delete_skip_and_ignore_paths() {
    let root = python_service("codebase-graph-rust-plan");
    fs::write(root.join("old.py"), "def old():\n    return 1\n").unwrap();
    fs::write(root.join("notes.txt"), "not source\n").unwrap();
    fs::write(root.join("unchanged.py"), "x=1\n").unwrap();
    fs::write(root.join("ignored.py"), "def ignored():\n    return 1\n").unwrap();
    fs::write(root.join(".codebaseGraphignore"), "ignored.py\n").unwrap();
    setup_fixture_repo(&root);

    fs::write(root.join("service.py"), "def helper():\n    return 2\n").unwrap();
    fs::write(root.join("new.py"), "def new():\n    return 3\n").unwrap();
    fs::remove_file(root.join("old.py")).unwrap();

    let value = run_json(&["plan", "--source-root", root.to_str().unwrap(), "--no-git"]);
    assert_json_array_contains(&value["would_rebuild"], "new.py");
    assert_json_array_contains(&value["would_rebuild"], "service.py");
    assert_json_array_contains(&value["would_delete"], "old.py");
    assert_json_array_contains(&value["would_skip"], "unchanged.py");
    assert_json_array_contains(&value["would_skip"], "notes.txt");
    assert!(!json_array_contains(&value["would_skip"], "ignored.py"));
    assert!(!json_array_contains(&value["ignored_paths"], "notes.txt"));
    assert_json_array_contains(&value["ignored_paths"], "ignored.py");
    assert_eq!(value["database_written"], false);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn materialize_honors_config_excludes() {
    let root = unique_temp_dir("codebase-graph-rust-config-excludes");
    fs::create_dir_all(root.join(".codebaseGraph")).unwrap();
    fs::write(root.join("keep.py"), "def keep():\n    return 1\n").unwrap();
    fs::write(root.join("skip.py"), "def skip():\n    return 1\n").unwrap();
    fs::write(
        root.join(".codebaseGraph").join("config.json"),
        r#"{"materialization":{"exclude":["skip.py"]}}"#,
    )
    .unwrap();

    let value = run_json(&["plan", "--source-root", root.to_str().unwrap(), "--no-git"]);
    assert_json_array_contains(&value["would_rebuild"], "keep.py");
    assert_json_array_contains(&value["ignored_paths"], "skip.py");
    assert!(!json_array_contains(&value["would_rebuild"], "skip.py"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn plan_includes_source_directories_named_build() {
    let root = unique_temp_dir("codebase-graph-rust-build-source-dir");
    let build_dir = root.join("src").join("cli").join("build");
    fs::create_dir_all(&build_dir).unwrap();
    fs::write(build_dir.join("mod.rs"), "fn helper() {}\n").unwrap();

    let value = run_json(&["plan", "--source-root", root.to_str().unwrap(), "--no-git"]);

    assert_json_array_contains(&value["would_rebuild"], "src/cli/build/mod.rs");
    assert!(!json_array_contains(
        &value["ignored_paths"],
        "src/cli/build/mod.rs"
    ));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn git_diff_plan_scopes_to_changed_paths() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let root = unique_temp_dir("codebase-graph-rust-git-diff");
    write_python_pair(&root);
    Command::new("git")
        .args(["init"])
        .current_dir(&root)
        .output()
        .unwrap();
    Command::new("git")
        .args(["add", "."])
        .current_dir(&root)
        .output()
        .unwrap();
    Command::new("git")
        .args([
            "-c",
            "user.email=test@example.com",
            "-c",
            "user.name=Test",
            "commit",
            "-m",
            "initial",
        ])
        .current_dir(&root)
        .output()
        .unwrap();
    setup_fixture_repo(&root);
    run(
        [
            "build",
            "--source-root",
            root.to_str().unwrap(),
            "--mode",
            "full",
            "--json",
        ],
        &mut Vec::new(),
    )
    .unwrap();

    fs::write(root.join("a.py"), "def a():\n    return 2\n").unwrap();
    let value = run_json(&[
        "plan",
        "--source-root",
        root.to_str().unwrap(),
        "--git-diff",
    ]);
    assert_json_array_contains(&value["would_rebuild"], "a.py");
    assert!(!json_array_contains(&value["would_rebuild"], "b.py"));
    assert!(!json_array_contains(&value["would_delete"], "b.py"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn parallel_materialize_reports_progress_events() {
    let root = unique_temp_dir("codebase-graph-rust-progress");
    write_python_pair(&root);

    let value = run_json(&[
        "build",
        "--source-root",
        root.to_str().unwrap(),
        "--no-git",
        "--parallel",
        "--progress",
    ]);
    assert_eq!(value["database_written"], false);
    let progress = value["progress_events"].as_array().unwrap();
    assert_eq!(
        progress.len(),
        1,
        "only the latest frame per phase is retained"
    );
    assert_eq!(progress[0]["phase"], "parsed");
    assert_eq!(progress[0]["current"], 2);
    assert_eq!(value["diff"]["added"][0], "a.py");
    assert_eq!(value["diff"]["added"][1], "b.py");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn setup_materializes_graph_and_writes_config() {
    let root = python_service("codebase-graph-rust-setup");

    let value = run_json(&[
        "install",
        "--repo-root",
        root.to_str().unwrap(),
        "--mode",
        "full",
        "--mcp-client",
        "none",
    ]);
    assert_eq!(value["ok"], true);
    assert_eq!(value["database_written"], false);
    assert!(root.join(".codebaseGraph").join("config.json").exists());
    assert_syntax_generation(&root, &value);
    let config: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root.join(".codebaseGraph").join("config.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(config["schema_version"], 3);
    assert_eq!(config["refresh"]["policy"], "leader");
    assert_eq!(config["refresh"]["backend"], "auto");
    assert_ne!(config["materialization"]["include_fts"], true);
    assert!(config["materialization"]
        .get("semantic_enrichment")
        .is_none());
    assert!(config["materialization"]
        .get("semantic_provider_mode")
        .is_none());
    assert_eq!(config["materialization"]["spill_chunk_mib"], 32);
    assert_eq!(config["materialization"]["max_parallelism"], 2);
    assert_eq!(config["mcp"]["server_name"], "codebase_graph");
    let instructions = fs::read_to_string(root.join("AGENTS.md")).unwrap();
    for expected in [
        "graph_syntax",
        "graph_search",
        "graph_context",
        "graph_query",
        "syntax <language>",
    ] {
        assert!(instructions.contains(expected), "missing {expected}");
    }
    for retired in [
        "--layer",
        "--node-type",
        "graph_change_impact",
        "graph_architecture_queries",
        "SyntaxCapture",
    ] {
        assert!(!instructions.contains(retired), "retired: {retired}");
    }
    let _ = fs::remove_dir_all(root);
}

fn write_python_pair(root: &Path) {
    fs::create_dir_all(root).unwrap();
    fs::write(root.join("a.py"), "def a():\n    return 1\n").unwrap();
    fs::write(root.join("b.py"), "def b():\n    return 1\n").unwrap();
}

#[test]
fn retired_inputs_are_rejected_even_with_help() {
    for command in ["build", "plan", "watch"] {
        for flag in ["--db", "--manifest", "--native-request", "--no-fts"] {
            let mut args = vec![command, flag];
            if flag != "--no-fts" {
                args.push("retired");
            }
            args.push("--help");
            assert!(run(args, &mut Vec::new()).is_err(), "{command} {flag}");
        }
    }
    for command in ["install", "reinstall"] {
        assert!(run([command, "--no-fts", "--help"], &mut Vec::new()).is_err());
    }
}
