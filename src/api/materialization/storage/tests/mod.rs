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

#[test]
fn rebuild_requires_explicit_unplanned_build() {
    let mut opts = MaterializeOptions {
        mode: "full".into(),
        ..Default::default()
    };
    assert!(target::rebuild(&opts));
    opts.plan_only = true;
    assert!(!target::rebuild(&opts));
    opts.plan_only = false;
    opts.intent = MaterializationIntent::Refresh;
    assert!(!target::rebuild(&opts));
}
