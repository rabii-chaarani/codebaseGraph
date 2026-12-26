mod lock_boundary;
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
#[test]
fn release_config_requires_both_toml_version_fields() {
    let mut issues = vec![];
    let package = serde_json::json!({"type":"toml","path":"crates/k-wiki/Cargo.toml","jsonpath":"$.package.version"});
    release_config::check_fields(&[package], &mut issues);
    assert_eq!(issues.len(), 1);
    assert!(issues[0].contains("$.dependencies['codebase-graph'].version"));
}
