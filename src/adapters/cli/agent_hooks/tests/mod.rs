use super::*;

#[test]
fn options_resolve_repo_local_config_by_default() {
    let expected_root = env::temp_dir().join("codebase-graph-agent-hooks-options-repo");
    let options = AgentHooksOptions::parse(
        &[
            "--repo-root".to_string(),
            expected_root.to_string_lossy().into_owned(),
        ],
        "install",
    )
    .unwrap();
    let (root, config) = options.paths().unwrap();
    assert!(root.is_absolute());
    assert_eq!(root, expected_root);
    assert_eq!(config, expected_root.join(".codebaseGraph/config.json"));
}
#[test]
fn foreign_id_is_ignored_only_when_running() {
    let mut output = Vec::new();
    let options =
        AgentHooksOptions::parse(&["--managed-id".into(), "other".into()], "run").unwrap();
    assert!(execute::run(&options, &mut output).is_ok());
    assert!(output.is_empty());
    assert!(manage::apply("install", &options).is_err());
}
