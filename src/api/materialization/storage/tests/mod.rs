use super::*;

#[test]
fn cleanup_rejects_existing_directory() {
    let path = std::env::temp_dir();
    assert!(remove::remove_path_if_exists(&path)
        .unwrap_err()
        .contains("unexpected directory"));
}

#[test]
fn managed_candidate_recovers_run() {
    assert_eq!(
        paths::run_root_from_candidate(Path::new("run/tmp/candidate")),
        Path::new("run")
    );
}
