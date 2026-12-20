use super::*;

#[test]
fn unsafe_only_names_have_a_default() {
    assert_eq!(crate::file_names::safe_name("---"), "repository");
}

#[test]
fn direct_override_allows_legacy_root_conflict() {
    let selector = RepoSelector {
        db_path: Some("direct".into()),
        ..Default::default()
    };
    let a = Path::new("a");
    let b = Path::new("b");
    assert!(conflict::validate(&selector, None, None, a, b).is_ok());
    assert!(conflict::validate(&RepoSelector::default(), None, None, a, b).is_err());
}
