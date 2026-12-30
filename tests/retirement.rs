use std::{fs, process::Command};
const BIN: &str = env!("CARGO_BIN_EXE_codebase-graph");

#[test]
fn removed_dependency_and_database_worker_cannot_be_selected() {
    for retired in ["ladybug-write-phase-v1", "ladybug-write-phase-v2"] {
        let out = Command::new(BIN)
            .args(["__codebase_graph_internal", retired])
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains("unknown internal command"));
    }
    let manifest = include_str!("../Cargo.toml");
    for name in [
        "lbug =",
        "bundled-windows-extensions",
        "ladybug-extensions",
        "lzma-rs",
    ] {
        assert!(
            !manifest.contains(name),
            "obsolete package dependency {name}"
        );
    }
}

#[test]
fn retired_switch_never_routes_reads_to_a_database() {
    let root = std::env::temp_dir().join(format!("retired-switch-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let out = Command::new(BIN)
        .env("CODEBASE_GRAPH_AST_V6", "0")
        .args(["check-health", "--json", "--repo-root"])
        .arg(&root)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("syntax-v6"));
    assert!(!root.join(".codebaseGraph/syntax-v6").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn only_syntax_artifacts() {
    let root = std::env::temp_dir().join(format!("syntax-only-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (name, text) in [
        ("file.rs", "fn sentinel() {}"),
        ("notes.md", "# sentinel"),
        ("notes.mdx", "# sentinel"),
    ] {
        fs::write(root.join(name), text).unwrap();
    }
    let out = Command::new(BIN)
        .env("CODEBASE_GRAPH_AST_V6", "0")
        .args(["build", "--json", "--repo-root"])
        .arg(&root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let response: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(
        response["phase_high_water_marks"]["materialization_worker_rss"].is_u64(),
        "{response}"
    );
    let dir = root.join(".codebaseGraph");
    let store = dir.join("syntax-v6");
    let snapshot = codebase_graph::api::SyntaxSnapshot::open(&store).unwrap();
    assert_eq!(snapshot.paths().collect::<Vec<_>>(), ["file.rs"]);
    assert!(snapshot.tree("file.rs").is_ok());
    for item in walkdir::WalkDir::new(&dir) {
        let item = item.unwrap();
        let name = item.file_name().to_string_lossy();
        assert!(!name.ends_with(".ldb") && !name.ends_with(".csv"));
        assert!(!matches!(
            name.as_ref(),
            "artifacts" | "native-staging" | "manifest.json"
        ));
    }
    drop(snapshot);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn installed_instructions_never_recommend_retired_tools() {
    let block = include_str!("../src/api/lifecycle/instructions.rs");
    for retired in [
        "graph_change_impact",
        "graph_architecture_queries",
        "--layer hybrid",
        "--layer semantic",
    ] {
        assert!(!block.contains(retired), "{retired}");
    }
}

#[test]
fn install_preview_uses_syntax_selection_without_creating_state() {
    let root = std::env::temp_dir().join(format!("syntax-preview-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (file, text) in [
        ("lib.rs", "fn demo() {}"),
        ("ignored.rs", "fn ignored() {}"),
        (".codebaseGraphignore", "ignored.rs"),
        ("notes.md", "# documentation"),
    ] {
        fs::write(root.join(file), text).unwrap();
    }
    let result = Command::new(BIN)
        .args([
            "install",
            "--dry-run",
            "--mcp-client",
            "none",
            "--json",
            "--repo-root",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(payload["storage_format"], "syntax-v6");
    assert_eq!(
        payload["materialization"]["would_rebuild"],
        serde_json::json!(["lib.rs"])
    );
    assert_eq!(
        payload["materialization"]["ignored_paths"],
        serde_json::json!(["ignored.rs"])
    );
    assert!(payload["materialization"].get("manifest_path").is_none());
    assert!(!root.join(".codebaseGraph").exists());
    fs::remove_dir_all(root).unwrap();
}
