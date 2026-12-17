use super::*;

#[test]
fn direct_locations_honor_explicit_database() {
    let selector = RepoSelector {
        db_path: Some("chosen".into()),
        ..Default::default()
    };
    let paths = RepoPaths::derive(Path::new("repo"));
    let (db, manifest) = direct::locations(&selector, None, Path::new("cfg"), &paths);
    assert_eq!(db, Path::new("chosen"));
    assert_eq!(manifest, paths.manifest_path);
}

#[test]
fn managed_root_resolves_from_configuration() {
    let cfg = GraphInstallConfig {
        storage_root: Some("store".into()),
        ..Default::default()
    };
    assert_eq!(
        managed::root(Some(&cfg), Path::new("a/config"), Path::new("b")),
        Path::new("a/store")
    );
}

#[test]
fn direct_selector_bypasses_managed_version() {
    let selector = RepoSelector {
        manifest_path: Some("file".into()),
        ..Default::default()
    };
    let cfg = GraphInstallConfig {
        schema_version: Some(3),
        ..Default::default()
    };
    assert_eq!(select::version(&selector, Some(&cfg)), None);
}
