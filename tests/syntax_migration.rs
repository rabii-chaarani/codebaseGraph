use serde_json::Value;
use std::{fs, path::Path, process::Command};
fn invoke(root: &Path, cmd: &str, extra: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_codebase-graph"))
        .env_remove("CODEBASE_GRAPH_AST_V6")
        .arg(cmd)
        .args(extra)
        .arg("--repo-root")
        .arg(root)
        .arg("--json")
        .output()
        .unwrap()
}
fn run(root: &Path, cmd: &str, extra: &[&str]) -> Value {
    let out = invoke(root, cmd, extra);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
#[test]
fn default_migration_is_writer_only() {
    let root = std::env::temp_dir().join(format!("migration-direct-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("a.rs"), "fn hello() {}").unwrap();
    assert_eq!(run(&root, "check-health", &[])["pending_migration"], true);
    assert!(!root.join(".codebaseGraph/syntax-v6").exists());
    let built = run(&root, "build", &["--no-git"]);
    assert_eq!(built["storage_format"], "syntax-v6");
    assert_eq!(built["artifacts_rebuilt"], 1);
    assert_eq!(
        run(&root, "codebase-search", &["hello"])["nodes"][0]["id"]["path"],
        "a.rs"
    );
    fs::remove_dir_all(root).unwrap();
}
fn fixture(name: &str, check: impl FnOnce(&Path)) {
    let root = std::env::temp_dir().join(format!("syntax-{name}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("a.rs"), "fn hello() {}").unwrap();
    check(&root);
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn install_refresh_and_held_reader() {
    fixture("install", |root| {
        let result = run(
            root,
            "install",
            &[
                "--mcp-client",
                "none",
                "--skip-mcp-config",
                "--agent-hooks",
                "none",
                "--instructions-target",
                "skip",
            ],
        );
        let path = root.join(".codebaseGraph/syntax-v6");
        let held = codebase_graph::api::SyntaxSnapshot::open(&path).unwrap();
        assert_eq!(result["storage_format"], "syntax-v6");
        assert_eq!(
            result["active_generation"],
            run(root, "check-health", &[])["generation"]
        );
        assert_eq!(result["materialization"]["rebuilt"], 1);
        assert!(result.get("database_path").is_none());
        fs::rename(root.join("a.rs"), root.join("b.rs")).unwrap();
        let watch = invoke(root, "watch", &["--once"]);
        assert!(
            watch.status.success(),
            "{}",
            String::from_utf8_lossy(&watch.stderr)
        );
        assert_eq!(
            run(root, "codebase-search", &["hello"])["nodes"][0]["id"]["path"],
            "b.rs"
        );
        assert!(held.tree("a.rs").is_ok());
        let same = run(root, "build", &[]);
        assert_eq!(same["skipped"], true);
        assert_eq!(same["artifacts_rebuilt"], 0);
    });
}
#[test]
fn refuse_ambiguous_and_unowned_destinations() {
    fixture("foreign", |root| {
        assert!(!invoke(root, "build", &["--db", "other.ldb"])
            .status
            .success());
        let dir = root.join(".codebaseGraph/syntax-v6");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("foreign"), "keep").unwrap();
        assert!(!invoke(root, "build", &[]).status.success());
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    });
}
fn legacy(root: &Path, release: &str, managed: bool) -> std::path::PathBuf {
    let state = root.join(".codebaseGraph");
    fs::create_dir(&state).unwrap();
    let (manifest, db) = if managed {
        let generation = state.join("storage/generations/gen-old");
        fs::create_dir_all(&generation).unwrap();
        let active = r#"{"schema_version":2,"generation_id":"old"}"#;
        fs::write(state.join("storage/active.json"), active).unwrap();
        fs::write(generation.join("metadata.json"), active).unwrap();
        fs::write(generation.join("READY"), "").unwrap();
        fs::write(generation.join("lease.lock"), "").unwrap();
        fs::write(
            state.join("config.json"),
            serde_json::json!({"schema_version":3,"package_version":release}).to_string(),
        )
        .unwrap();
        (
            generation.join("manifest.json"),
            generation.join("graph.ldb"),
        )
    } else {
        let name = root
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .replace('.', "_");
        (
            state.join("manifest.json"),
            state.join(format!("{name}_graph.ldb")),
        )
    };
    fs::write(&db, "legacy bytes").unwrap();
    fs::write(manifest,r#"{"schema_version":5,"ontology":"code_ontology_v1","parser_version":"native-rust-cli-v1","files":{}}"#).unwrap();
    db
}
#[test]
fn preserves_legacy_publications_and_retries_failed_edits() {
    for version in ["4.2.1", "5.2.0"] {
        for managed in [false, true] {
            fixture(&format!("migrate-{version}-{managed}"), |root| {
                let db = legacy(root, version, managed);
                let first = run(root, "build", &[]);
                assert_eq!(first["cleanup_pending"], true);
                assert_eq!(first["diff"]["added"], serde_json::json!(["a.rs"]));
                fs::write(root.join("a.rs"), [255]).unwrap();
                assert!(!invoke(root, "build", &[]).status.success());
                assert_eq!(
                    run(root, "check-health", &[])["generation"],
                    first["active_generation"]
                );
                fs::write(root.join("a.rs"), "fn second() {}").unwrap();
                let edited = run(root, "build", &[]);
                assert_ne!(edited["active_generation"], first["active_generation"]);
                assert_eq!(fs::read_to_string(db).unwrap(), "legacy bytes");
            });
        }
    }
}

#[test]
fn reject_invalid_versions_before_install() {
    for version in [1, 100] {
        fixture(&format!("config-{version}"), |root| {
            let dir = root.join(".codebaseGraph");
            fs::create_dir(&dir).unwrap();
            let config = dir.join("config.json");
            let bytes = serde_json::json!({"schema_version":version}).to_string();
            fs::write(&config, &bytes).unwrap();
            assert!(!invoke(
                root,
                "install",
                &[
                    "--mcp-client",
                    "none",
                    "--skip-mcp-config",
                    "--agent-hooks",
                    "none",
                    "--instructions-target",
                    "skip"
                ]
            )
            .status
            .success());
            assert_eq!(fs::read_to_string(config).unwrap(), bytes);
        });
    }
}
#[test]
fn reject_substituted_store() {
    fixture("owner", |root| {
        run(root, "build", &[]);
        fs::write(
            root.join(".codebaseGraph/syntax-v6/syntax-owner"),
            "changed",
        )
        .unwrap();
        assert!(!invoke(root, "codebase-search", &["hello"]).status.success());
        assert!(!invoke(root, "build", &[]).status.success());
    });
}
#[test]
fn reject_unsupported_direct_manifest_on_install() {
    fixture("unsupported", |root| {
        legacy(root, "5.2.0", false);
        fs::write(root.join(".codebaseGraph/manifest.json"), "{}").unwrap();
        assert!(!invoke(
            root,
            "install",
            &[
                "--mcp-client",
                "none",
                "--skip-mcp-config",
                "--agent-hooks",
                "none",
                "--instructions-target",
                "skip"
            ]
        )
        .status
        .success());
        assert!(!root.join(".codebaseGraph/syntax-v6/active").exists());
    });
}
