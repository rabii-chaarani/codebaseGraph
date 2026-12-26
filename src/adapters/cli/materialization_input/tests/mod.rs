use super::*;

#[test]
fn materialize_request_maps_command_options_to_public_contract() {
    let options = MaterializeOptions::parse(&[
        "--repo-root".to_string(),
        "/tmp/project".to_string(),
        "--db".to_string(),
        "/tmp/project/graph.db".to_string(),
        "--mode".to_string(),
        "incremental".to_string(),
        "--no-fts".to_string(),
        "--git-diff".to_string(),
        "--include".to_string(),
        "src/**/*.rs".to_string(),
        "--single-thread".to_string(),
        "--spill-chunk-mib".to_string(),
        "16".to_string(),
        "--max-parallelism".to_string(),
        "3".to_string(),
    ])
    .expect("command options should parse");

    let request = materialize_request(&options, OutputFormat::Block);

    assert_eq!(
        request.repo.repo_root.as_deref(),
        Some(std::path::Path::new("/tmp/project"))
    );
    assert_eq!(
        request.repo.db_path.as_deref(),
        Some(std::path::Path::new("/tmp/project/graph.db"))
    );
    assert_eq!(request.mode, "incremental");
    assert!(!request.include_fts);
    assert!(request.git_diff);
    assert_eq!(request.include_patterns, ["src/**/*.rs"]);
    assert!(!request.parallel);
    assert_eq!(request.spill_chunk_mib, Some(16));
    assert_eq!(request.max_parallelism, Some(3));
    assert_eq!(request.output_format, OutputFormat::Block);
}

#[test]
fn materialize_options_reject_removed_memory_flags_and_invalid_tuning() {
    for flag in ["--worker-memory-mib", "--rust-memory-mib"] {
        let error = MaterializeOptions::parse(&[flag.into(), "1".into()]).unwrap_err();
        assert!(error.contains(flag), "{error}");
    }
    assert!(MaterializeOptions::parse(&["--max-parallelism".into(), "many".into()]).is_err());
    assert!(MaterializeOptions::parse(&["--spill-chunk-mib".into(), "0".into()]).is_err());
}
#[test]
fn git_base_implies_diff_selection() {
    let mut options = MaterializeOptions::default();
    options
        .apply_selection(&["--git-base".into(), "HEAD".into()], 0)
        .unwrap();
    assert!(options.input.git_diff);
    assert_eq!(options.input.git_base.as_deref(), Some("HEAD"));
}
