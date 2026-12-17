use super::{
    has_partial_migration_failure, install_repository, merge_legacy_migration_result,
    InstallOutcome, DEFAULT_MEMORY_SECTIONS, INSTRUCTION_END, INSTRUCTION_START,
    MEMORY_INSTRUCTION_END, MEMORY_INSTRUCTION_START,
};
use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn install_repository_initializes_and_reuses_local_wiki_state() {
    let root = unique_temp_dir("install");

    let outcome = install_repository(&root).expect("initialize repository state");
    assert!(matches!(outcome, InstallOutcome::Initialized { .. }));
    for directory in [
        ".kwiki/staging",
        ".kwiki/generations",
        ".kwiki/cache",
        ".kwiki/site",
    ] {
        assert!(root.join(directory).is_dir(), "missing {directory}");
    }
    let source =
        fs::read_to_string(root.join("knowledge/index.md")).expect("read starter bundle index");
    assert!(source.contains("okf_version:"));
    assert!(source.contains("Repository Knowledge"));
    let memory_index = root.join("knowledge/memory/index.md");
    let memory_source = fs::read_to_string(&memory_index).expect("read memory area index");
    assert!(memory_source.contains("# Agent Memory"));
    for (section, expected) in DEFAULT_MEMORY_SECTIONS {
        let section_index = root.join(format!("knowledge/memory/{section}/index.md"));
        assert_eq!(
            fs::read_to_string(section_index).expect("read memory section index"),
            expected
        );
    }

    fs::write(&memory_index, "# Team Memory\n").expect("customize memory area index");
    let semantic_index = root.join("knowledge/memory/semantic/index.md");
    fs::write(&semantic_index, "# Team Facts\n").expect("customize memory section index");

    let repeat = install_repository(&root).expect("reuse repository state");
    assert!(matches!(repeat, InstallOutcome::AlreadyInitialized { .. }));
    assert_eq!(
        fs::read_to_string(memory_index).expect("read preserved memory area index"),
        "# Team Memory\n"
    );
    assert_eq!(
        fs::read_to_string(semantic_index).expect("read preserved memory section index"),
        "# Team Facts\n"
    );

    fs::remove_dir_all(root).expect("remove temp root");
}

#[test]
fn install_repository_upserts_separate_wiki_and_memory_workflows_in_both_instruction_files() {
    let root = unique_temp_dir("instructions");
    for file_name in ["AGENTS.md", "CLAUDE.md"] {
        let stale_workflow = if file_name == "CLAUDE.md" {
            "\n<!-- k-wiki:start -->\nstale wiki workflow\n<!-- k-wiki:end -->\n\n<!-- agent-memory:start -->\nstale memory workflow\n<!-- agent-memory:end -->\n"
        } else {
            ""
        };
        fs::write(
                root.join(file_name),
                format!(
                    "before\n\n<!-- codebaseGraph:start -->\ngraph instructions\n<!-- codebaseGraph:end -->\n\nafter{stale_workflow}"
                ),
            )
            .expect("seed instructions");
    }

    install_repository(&root).expect("install repository");
    let initial = ["AGENTS.md", "CLAUDE.md"].map(|file_name| {
        let text = fs::read_to_string(root.join(file_name)).expect("read instructions");
        assert!(text.contains("before"));
        assert!(text.contains("after"));
        assert!(text.contains("<!-- codebaseGraph:start -->"));
        assert!(text.contains(INSTRUCTION_START));
        assert!(text.contains(MEMORY_INSTRUCTION_START));
        let wiki = managed_instruction_block(text.as_str(), INSTRUCTION_START, INSTRUCTION_END);
        assert!(wiki.contains("## k-wiki workflow"));
        assert!(wiki.contains("wiki_validate"));
        assert!(wiki.contains("wiki_check_links"));
        assert!(wiki.contains("wiki_build"));
        assert!(!wiki.contains("wiki_memory_"));
        let memory = managed_instruction_block(
            text.as_str(),
            MEMORY_INSTRUCTION_START,
            MEMORY_INSTRUCTION_END,
        );
        for heading in [
            "## Agent-memory workflow",
            "### Recall checkpoints",
            "### Semantic memory",
            "### Episodic memory",
            "### Procedural memory",
            "### Recording checkpoint",
            "### Review and lifecycle",
        ] {
            assert!(memory.contains(heading), "missing {heading}");
        }
        assert!(memory.contains("wiki_memory_recall"));
        assert!(memory.contains("wiki_memory_record"));
        assert!(memory.contains("wiki_memory_transition"));
        assert!(memory.contains("At the start of every non-trivial repository task"));
        assert!(memory.contains("Recall may be skipped only for mechanical formatting"));
        assert!(memory.contains("kind: \"semantic\""));
        assert!(memory.contains("kind: \"episodic\""));
        assert!(memory.contains("kind: \"procedural\""));
        assert!(memory.contains("stable repository facts, terminology, invariants"));
        assert!(memory.contains("distilled outcomes from prior repository work"));
        assert!(memory.contains("verified runbooks, workflows, repeatable operations"));
        assert!(memory.contains("include structured provenance"));
        assert!(memory.contains("Never store raw sessions, copied tool output"));
        assert!(memory.contains("candidate -> active | quarantined"));
        assert!(memory.contains("active -> superseded | quarantined"));
        assert!(memory.contains("quarantined -> candidate"));
        assert!(memory.contains("`superseded` is terminal"));
        assert!(!memory.contains("wiki_validate"));
        assert!(!text.contains("stale wiki workflow"));
        assert!(!text.contains("stale memory workflow"));
        assert_eq!(text.matches(INSTRUCTION_START).count(), 1);
        assert_eq!(text.matches(MEMORY_INSTRUCTION_START).count(), 1);
        text
    });
    assert_eq!(
        managed_instruction_block(
            &initial[0],
            MEMORY_INSTRUCTION_START,
            MEMORY_INSTRUCTION_END,
        ),
        managed_instruction_block(
            &initial[1],
            MEMORY_INSTRUCTION_START,
            MEMORY_INSTRUCTION_END,
        ),
    );

    install_repository(&root).expect("rerun install repository");
    for (file_name, expected) in ["AGENTS.md", "CLAUDE.md"].into_iter().zip(initial) {
        assert_eq!(
            fs::read_to_string(root.join(file_name)).expect("read updated instructions"),
            expected
        );
    }

    fs::remove_dir_all(root).expect("remove temp root");
}

fn managed_instruction_block<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, after_start) = text.split_once(start).expect("managed block start");
    let (block, _) = after_start.split_once(end).expect("managed block end");
    block
}

#[test]
fn failed_post_install_migration_keeps_the_install_payload_and_recovery() {
    let mut payload = json!({
        "action": "created",
        "path": "/repo/.codex/config.toml",
        "legacy_cleanup": {"action": "unchanged"},
    });
    let recovery = json!({
        "local_config": "/repo/.codex/config.toml",
        "shared_config": "/home/.codex/config.toml",
        "preserved_as": "k_wiki_structuralfactory_deadbeef",
    });

    merge_legacy_migration_result(
        &mut payload,
        Err("partial migration: shared config became unavailable".to_string()),
        false,
        recovery.clone(),
    )
    .expect("post-install migration failures should remain structured results");

    assert_eq!(payload["action"], "installed_but_migration_incomplete");
    assert_eq!(payload["legacy_cleanup"]["action"], "failed");
    assert_eq!(payload["legacy_cleanup"]["recovery"], recovery);
    assert!(has_partial_migration_failure(&payload));
}

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after unix epoch")
        .as_nanos();
    let path =
        std::env::temp_dir().join(format!("k_wiki_{prefix}_{}_{}", std::process::id(), unique));
    fs::create_dir_all(&path).expect("create temp directory");
    path
}
#[test]
fn memory_directories_reject_files_without_overwriting() {
    let root = unique_temp_dir("memory_file");
    let file = root.join("memory");
    fs::write(&file, "unchanged").unwrap();
    assert!(super::directory::ensure(&root, "memory", "memory area", "knowledge bundle").is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "unchanged");
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn verification_rejects_non_string_arguments_before_registration() {
    let payload = json!({"descriptor":{"command":"k-wiki","args":["mcp",false]}});
    let result =
        super::verification::verify_installed_server(&payload, std::path::Path::new("unused"));
    assert_eq!(result["ok"], false);
    assert!(result.to_string().contains("args were not strings"));
}
#[test]
fn legacy_registration_needs_a_bundle_not_a_plain_directory() {
    let root = unique_temp_dir("missing_index");
    let args = vec!["mcp".to_string(), root.to_string_lossy().into_owned()];
    assert!(super::legacy::configured_bundle_path(&args).is_err());
    fs::write(root.join("index.md"), "ok").unwrap();
    assert_eq!(
        super::legacy::configured_bundle_path(&args).unwrap(),
        root.canonicalize().unwrap()
    );
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn all_clients_is_case_insensitive_but_specific_spelling_is_preserved() {
    let all = super::clients::selected(" All ");
    assert_eq!(all, codebase_graph::api::supported_mcp_clients());
    assert_eq!(super::clients::selected(" Codex "), ["Codex"]);
}
