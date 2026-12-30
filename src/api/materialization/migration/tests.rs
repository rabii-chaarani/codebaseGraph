use super::*;
use crate::scan::syntax::collect;
#[test]
fn stale_worker_may_not_publish_after_schema_change() {
    for version in [1, 100] {
        let root = crate::test_paths::unique_temp_dir("syntax-stale-config");
        let paths = RepoPaths::derive(&root);
        fs::create_dir_all(&paths.state_dir).unwrap();
        fs::write(&paths.config_path, r#"{"schema_version":3}"#).unwrap();
        let options = MaterializeOptions {
            source_root: Some(root),
            config: Some(paths.config_path.clone()),
            storage_root: Some(paths.state_dir.join("storage")),
            ..Default::default()
        };
        let request = build_request(&options).unwrap();
        fs::write(
            &paths.config_path,
            serde_json::json!({"schema_version":version}).to_string(),
        )
        .unwrap();
        let owner = RepositoryIdentity::capture(&options.selector()).unwrap();
        assert!(run(&options, &owner, &request).is_err());
        assert!(!paths.state_dir.join("syntax-v6/active").exists());
    }
}
#[test]
fn interrupted_direct_migration_then_managed_install() {
    let root = crate::test_paths::unique_temp_dir("syntax-interrupted-install");
    fs::create_dir(&root).unwrap();
    let paths = RepoPaths::derive(&root);
    let mut options = MaterializeOptions {
        source_root: Some(root.clone()),
        ..Default::default()
    };
    let first = RepositoryIdentity::capture(&options.selector()).unwrap();
    run(&options, &first, &build_request(&options).unwrap()).unwrap();
    fs::write(root.join("new.rs"), "struct Added;").unwrap();
    let dir = paths.state_dir.join("syntax-v6");
    let inputs = collect(&build_request(&options).unwrap()).unwrap();
    assert!(Writer::acquire(&dir)
        .unwrap()
        .publish_checked(inputs, true, || Err(invalid("interrupted")))
        .is_err());
    assert!(dir.join("publication").exists());
    fs::write(&paths.config_path, r#"{"schema_version":3}"#).unwrap();
    options.config = Some(paths.config_path);
    let owner = RepositoryIdentity::capture(&options.selector()).unwrap();
    run(&options, &owner, &build_request(&options).unwrap()).unwrap();
    assert!(!dir.join("publication").exists());
}
