use super::*;

#[test]
fn graph_schema_outputs_block_and_json() {
    let mut block = Vec::new();
    run(["schema"], &mut block).unwrap();
    let block_text = String::from_utf8(block).unwrap();
    assert!(block_text.starts_with("schema\n"));
    assert!(block_text.contains("tree_key"));
    assert!(!block_text.trim_start().starts_with('{'));

    let mut json_output = Vec::new();
    run(["schema", "--json"], &mut json_output).unwrap();
    let json_text = String::from_utf8(json_output).unwrap();
    assert!(!json_text.contains("\n  "));
    let value: serde_json::Value = serde_json::from_str(&json_text).unwrap();
    assert!(value.get("ontology").is_none());
    assert!(value.get("context_profiles").is_none());
    assert_eq!(value["node_id"], json!(["path", "tree_key", "ordinal"]));
}

#[test]
fn graph_syntax_outputs_language_catalog_and_validates_language() {
    let mut block = Vec::new();
    run(["syntax", "rust"], &mut block).unwrap();
    let block_text = String::from_utf8(block).unwrap();
    assert!(block_text.starts_with("syntax\n"));
    assert!(block_text.contains("function_item"));

    for name in ["markdown", "mdx", "custom"] {
        assert!(run(["syntax", name, "--json"], &mut Vec::new()).is_err());
    }
    let mut css_output = Vec::new();
    run(["syntax", "css", "--json"], &mut css_output).unwrap();
    let css: serde_json::Value = serde_json::from_slice(&css_output).unwrap();
    assert_eq!(css["language"], "css");
    assert!(css["nodes"]
        .as_array()
        .is_some_and(|nodes| nodes.iter().any(|node| node["type"] == "rule_set")));

    let mut tsx_output = Vec::new();
    run(["syntax", "tsx", "--json"], &mut tsx_output).unwrap();
    let tsx: serde_json::Value = serde_json::from_slice(&tsx_output).unwrap();
    assert_eq!(tsx["language"], "tsx");
    assert!(tsx["nodes"]
        .as_array()
        .is_some_and(|nodes| nodes.iter().any(|node| node["type"] == "jsx_element")));

    let mut javascript_output = Vec::new();
    run(["syntax", "javascript", "--json"], &mut javascript_output).unwrap();
    let javascript: serde_json::Value = serde_json::from_slice(&javascript_output).unwrap();
    assert_eq!(javascript["language"], "javascript");
    assert!(javascript["nodes"]
        .as_array()
        .is_some_and(|nodes| nodes.iter().any(|node| node["type"] == "jsx_element")));

    let mut html_output = Vec::new();
    run(["syntax", "html", "--json"], &mut html_output).unwrap();
    let html: serde_json::Value = serde_json::from_slice(&html_output).unwrap();
    assert_eq!(html["language"], "html");
    assert!(html["nodes"]
        .as_array()
        .is_some_and(|nodes| nodes.iter().any(|node| node["type"] == "element")));

    let mut webassembly_output = Vec::new();
    run(["syntax", "webassembly", "--json"], &mut webassembly_output).unwrap();
    let webassembly: serde_json::Value = serde_json::from_slice(&webassembly_output).unwrap();
    assert_eq!(webassembly["language"], "webassembly");
    assert!(webassembly["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["type"] == "module_field_func"));

    let mut help = Vec::new();
    run(["syntax", "--help"], &mut help).unwrap();
    assert!(String::from_utf8(help).unwrap().contains("--language"));
    assert!(run(["syntax"], &mut Vec::new())
        .unwrap_err()
        .contains("language"));
}
#[test]
fn graph_query_helpers_outputs_helper_catalog() {
    let mut block = Vec::new();
    run(["query-helpers"], &mut block).unwrap();
    let block_text = String::from_utf8(block).unwrap();
    assert!(block_text.starts_with("query-helpers\n"));
    assert!(block_text.contains("(function_item"));

    let mut json_output = Vec::new();
    run(["query-helpers", "--json"], &mut json_output).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&json_output).unwrap();
    assert_eq!(value["language"], "rust");
    assert_eq!(value["query"], "(function_item name: (identifier) @name)");
    assert_eq!(value["max_query_bytes"], 4096);
}

#[test]
fn retired_commands_and_options_are_unavailable() {
    for args in [
        vec!["codebase-architecture-queries", "--group", "overview"],
        vec!["codebase-search", "helper", "--layer", "semantic"],
        vec!["codebase-search", "helper", "--layer", "hybrid"],
        vec!["codebase-context", "helper"],
        vec!["codebase-context", "--node-type", "Function"],
        vec!["check-health", "--confirm-legacy-quiescence"],
        vec!["graph-query", "MATCH (n) RETURN n"],
        vec!["graph-query", "--parameters", "{}"],
        vec![
            "graph-query",
            "--language",
            "rust",
            "--query",
            "(identifier)",
            "--parameters",
            "{}",
        ],
    ] {
        assert!(run(args.clone(), &mut Vec::new()).is_err(), "{args:?}");
    }
}
#[test]
fn setup_indexes_documented_language_defaults() {
    let root = unique_temp_dir("codebase-graph-language-defaults");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "pub struct RustService;\nimpl RustService { pub fn run(&self) {} }\npub fn rust_helper() { RustService.run(); }\n",
    )
    .unwrap();
    fs::write(
        root.join("src/main.go"),
        "package main\nimport \"fmt\"\nfunc GoHelper() { fmt.Println(\"ok\") }\n",
    )
    .unwrap();
    fs::write(
        root.join("src/service.c"),
        "#include <stdio.h>\nstruct CService { int id; };\nint c_helper() { printf(\"ok\"); return 1; }\n",
    )
    .unwrap();
    fs::write(
        root.join("src/service.cpp"),
        "#include <iostream>\nclass CppService { public: void run() { cpp_helper(); } };\nint cpp_helper() { return 1; }\n",
    )
    .unwrap();
    fs::write(
        root.join("src/solver.f90"),
        "module fortran_service\ncontains\nsubroutine fortran_helper()\nuse iso_fortran_env\ncall run()\nend subroutine fortran_helper\nend module fortran_service\n",
    )
    .unwrap();
    fs::write(
        root.join("src/service.wat"),
        "(module $wasm_service\n  (type $binary (func (param i32 i32) (result i32)))\n  (import \"env\" \"log\" (func $log (param i32)))\n  (func $wasm_helper (export \"add\") (param i32 i32) (result i32)\n    local.get 0\n    call $log\n    local.get 1\n    i32.add))\n",
    )
    .unwrap();

    let mut setup_output = Vec::new();
    run(
        [
            "install",
            "--repo-root",
            root.to_str().unwrap(),
            "--mode",
            "full",
            "--mcp-client",
            "none",
            "--json",
        ],
        &mut setup_output,
    )
    .unwrap();
    let setup_value: serde_json::Value = serde_json::from_slice(&setup_output).unwrap();
    assert_eq!(setup_value["ok"], true);
    let diagnostics = setup_value["diagnostics"].as_array().unwrap();
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic
            .as_str()
            .unwrap()
            .contains("Skipped unsupported file: src/")),
        "supported language files should not be skipped: {diagnostics:?}"
    );

    let snapshot =
        crate::api::SyntaxSnapshot::open(&root.join(".codebaseGraph/syntax-v6")).unwrap();
    for path in [
        "src/lib.rs",
        "src/main.go",
        "src/service.c",
        "src/service.cpp",
        "src/solver.f90",
        "src/service.wat",
    ] {
        assert!(snapshot.tree(path).is_ok(), "{path} should be materialized");
    }

    for symbol in [
        "RustService",
        "GoHelper",
        "CService",
        "CppService",
        "fortran_service",
        "$wasm_service",
        "$wasm_helper",
        "$binary",
        "log",
    ] {
        let mut search_output = Vec::new();
        run(
            [
                "codebase-search",
                symbol,
                "--repo-root",
                root.to_str().unwrap(),
                "--limit",
                "5",
                "--json",
            ],
            &mut search_output,
        )
        .unwrap();
        let search_value: serde_json::Value = serde_json::from_slice(&search_output).unwrap();
        assert!(
            search_value["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|hit| hit["preview"]
                    .as_str()
                    .is_some_and(|text| text.contains(symbol))),
            "{symbol} should be searchable: {search_value}"
        );
    }

    drop(snapshot);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn graph_search_default_output_is_block() {
    let root = python_service("codebase-graph-rust-search-block");

    setup_fixture_repo(&root);

    let mut output = Vec::new();
    run(
        [
            "codebase-search",
            "helper",
            "--repo-root",
            root.to_str().unwrap(),
        ],
        &mut output,
    )
    .unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.starts_with("search\n"));
    assert!(text.contains("helper"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn search_and_context_use_same_ordered_syntax_identity() {
    let root = python_service("codebase-graph-context");
    setup_fixture_repo(&root);
    let path = root.to_str().unwrap();
    let found = run_json(&[
        "codebase-search",
        "--label",
        "helper",
        "--kind",
        "identifier",
        "--path",
        "service.py",
        "--repo-root",
        path,
    ]);
    let id = &found["nodes"][0]["id"];
    assert_eq!(id["path"], "service.py");
    let context = |node: &serde_json::Value, relation: &str| {
        run_json(&[
            "codebase-context",
            "--node-id",
            &node.to_string(),
            "--relation",
            relation,
            "--repo-root",
            path,
        ])
    };
    let enclosing = run_json(&[
        "codebase-context",
        "--path",
        "service.py",
        "--byte",
        "4",
        "--repo-root",
        path,
    ]);
    assert_eq!(enclosing["nodes"][0]["id"], *id);
    let parent = context(id, "parent");
    assert_eq!(parent["nodes"][0]["kind"], "function_definition");
    let children = context(&parent["nodes"][0]["id"], "children");
    assert_eq!(children["nodes"][0]["id"], *id);
    let children = children["nodes"].as_array().unwrap();
    assert!(children.len() > 1);
    assert!(children
        .windows(2)
        .all(|pair| pair[0]["id"]["ordinal"].as_u64().unwrap()
            < pair[1]["id"]["ordinal"].as_u64().unwrap()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn graph_health_reports_syntax_generation_and_stale_sources() {
    let root = python_service("health");
    let health = || run_json(&["check-health", "--repo-root", root.to_str().unwrap()]);
    let empty = health();
    assert_eq!(empty["pending_migration"], true);
    assert_eq!(empty["graph_readable"], false);
    assert!(empty["generation"].is_null());
    assert!(!root.join(".codebaseGraph").exists());
    setup_fixture_repo(&root);
    let value = health();
    assert_eq!(value["format"], "syntax-v6");
    assert_eq!(value["graph_readable"], true);
    assert_eq!(value["generation"].as_str().unwrap().len(), 64);
    assert_eq!(value["freshness"], "indexed_sources_match");
    assert_eq!(value["diagnostics"], json!([]));
    assert_eq!(value["pending_migration"], false);
    for key in [
        "database_exists",
        "manifest_exists",
        "logical_database_bytes",
        "maintenance",
    ] {
        assert!(value.get(key).is_none());
    }
    fs::remove_file(root.join("service.py")).unwrap();
    assert_eq!(health()["freshness"], "stale_or_unavailable");
    let offline = run_json(&[
        "codebase-search",
        "helper",
        "--repo-root",
        root.to_str().unwrap(),
    ]);
    assert_eq!(offline["nodes"][0]["preview"], "helper");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn legacy_installation_is_not_read_as_syntax_or_overwritten() {
    let root = unique_temp_dir("legacy-health");
    crate::test_config::write_legacy_root(&root);
    let before = fs::read(root.join(".codebaseGraph/config.json")).unwrap();
    let health = run_json(&["check-health", "--repo-root", root.to_str().unwrap()]);
    assert_eq!(health["pending_migration"], true);
    assert_eq!(health["graph_readable"], false);
    let error = run(
        ["build", "--repo-root", root.to_str().unwrap()],
        &mut Vec::new(),
    )
    .unwrap_err();
    assert!(error.contains("reinstall"));
    assert_eq!(
        fs::read(root.join(".codebaseGraph/config.json")).unwrap(),
        before
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn graph_query_reports_native_captures_and_truncation() {
    let root = python_service("native-query");
    fs::write(
        root.join("service.py"),
        "def helper():\n    return 1\n\ndef other():\n    return helper()\n",
    )
    .unwrap();
    setup_fixture_repo(&root);
    let query = |limit: &str| {
        run_json(&[
            "graph-query",
            "--language",
            "python",
            "--query",
            "(function_definition name: (identifier) @name)",
            "--path",
            "service.py",
            "--limit",
            limit,
            "--repo-root",
            root.to_str().unwrap(),
        ])
    };
    for (limit, count, truncated) in [("1", 1, true), ("2", 2, false)] {
        let payload = query(limit);
        assert_eq!(payload["matches"].as_array().unwrap().len(), count);
        assert_eq!(payload["truncated"], truncated);
        assert_eq!(payload["complete"], !truncated);
        let group = &payload["matches"][0];
        assert_eq!(group["path"], "service.py");
        assert_eq!(group["captures"][0]["capture"], "name");
        assert_eq!(group["captures"][0]["id"]["path"], "service.py");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn graph_query_rejects_write_like_statements() {
    let error = run(
        ["graph-query", "MATCH (n) DELETE n", "--repo-root", "."],
        &mut Vec::new(),
    )
    .unwrap_err();
    assert!(error.contains("unknown query option"));
}

#[test]
fn graph_metadata_help_tracks_command_names() {
    for command in [
        "codebase-search",
        "codebase-context",
        "graph-query",
        "syntax",
        "schema",
        "query-helpers",
        "check-health",
    ] {
        let mut output = Vec::new();
        run([command, "--help"], &mut output).unwrap();
        let help = String::from_utf8(output).unwrap();
        assert!(help.starts_with(&format!("codebase-graph {command} ")));
        for retired in [
            "--profile",
            "--layer",
            "--statement",
            "--parameters",
            "--db",
            "--manifest",
        ] {
            assert!(!help.contains(retired));
        }
    }
}
