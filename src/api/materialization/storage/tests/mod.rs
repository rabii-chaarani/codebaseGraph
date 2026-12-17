use super::*;

#[test]
fn cleanup_rejects_existing_directory() {
    let path = std::env::temp_dir();
    assert!(remove::remove_path_if_exists(&path)
        .unwrap_err()
        .contains("unexpected directory"));
}
