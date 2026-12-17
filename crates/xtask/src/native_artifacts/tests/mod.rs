#[test]
fn missing_provenance_is_reported_before_archive_checks() {
    let root = crate::unique_temp_dir("empty-native-artifacts").unwrap();
    let error = super::validation::validate_native_artifact_set(&root, "1.0.0", &"a".repeat(40))
        .unwrap_err();
    assert_eq!(error, "expected 2 provenance files, found 0");
    std::fs::remove_dir(root).unwrap();
}
