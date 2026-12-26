use super::*;

#[test]
fn explicit_paths_win_over_git() {
    let options = MaterializeOptions {
        candidate_paths: vec!["./lib\\a.rs".into(), "lib/a.rs".into(), "  ".into()],
        use_git: true,
        ..Default::default()
    };
    assert_eq!(
        candidates::select(Path::new("."), &options).unwrap(),
        ["lib/a.rs"]
    );
}
