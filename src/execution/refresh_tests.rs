use super::{fixtures, refresh_plan};
use std::path::Path;

#[test]
fn changed_refresh_determines_eligibility_without_spooling() {
    let root = crate::test_paths::unique_temp_dir("refresh-before-spool");
    let (source, state) = fixtures::scanned_source(&root, "pub fn pending() {}");
    let request = fixtures::request(&source, &state, None, Vec::new());
    let response = refresh_plan(&request).unwrap();
    assert_eq!(response.diff.added, ["src/lib.rs"]);
    assert!(!Path::new(&request.staging_dir)
        .join("source-snapshots")
        .exists());
    let explicit = super::plan_materialization(&request).unwrap();
    assert_eq!(explicit.diff.added, response.diff.added);
    assert!(Path::new(&request.staging_dir)
        .join("source-snapshots")
        .is_dir());
    std::fs::remove_dir_all(root).unwrap();
}
