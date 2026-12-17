use super::*;
#[test]
fn page_and_directory_dot_prefix_policies_stay_distinct() {
    assert_eq!(
        segments::normalize_relative_path("./page", true).unwrap(),
        ["page"]
    );
    assert!(segments::normalize_relative_path("./page", false).is_err());
    for path in ["../x", "foo/../bar", " "] {
        assert!(segments::normalize_relative_path(path, true).is_err());
    }
}
#[test]
fn frontmatter_merge_only_inherits_extensions() {
    let existing = BTreeMap::from([
        ("other".to_owned(), YamlValue::Bool(true)),
        ("title".to_owned(), YamlValue::Bool(false)),
    ]);
    let kept = frontmatter::inherited(existing);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept.get("other"), Some(&YamlValue::Bool(true)));
}
