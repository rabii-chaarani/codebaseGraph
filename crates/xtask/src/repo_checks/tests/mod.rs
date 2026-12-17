use super::*;
#[test]
fn gate_rejects_duplicate_sha_and_missing_values() {
    for (args, error) in [
        (
            vec!["--source-sha", "abc", "--source-sha", "def"],
            "--source-sha may only be provided once",
        ),
        (vec!["--confirm"], "--confirm requires a value"),
        (vec!["--source-sha"], "--source-sha requires a value"),
        (
            vec!["--release-candidate"],
            "--release-candidate requires --source-sha",
        ),
    ] {
        assert_eq!(
            options::parse(args.into_iter().map(String::from))
                .err()
                .unwrap(),
            error
        );
    }
}
#[test]
fn docs_paths_require_literal_components_before_filesystem_access() {
    for path in [
        "docs.py",
        "docs/../docs/a.py",
        "doc/a.py",
        "docs/x.PY",
        "docs/a.py/..",
    ] {
        assert!(!docs::eligible(Path::new(path)), "{path}");
    }
    assert!(docs::eligible(Path::new("docs/nested/example.py")));
}
