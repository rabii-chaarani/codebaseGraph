use super::*;
#[test]
fn empty_yaml_and_missing_delimiters_are_distinct() {
    assert!(document::parse_document("---\n---\nbody")
        .unwrap()
        .frontmatter
        .is_empty());
    let error = document::parse_document("---\nbody").unwrap_err();
    assert_eq!(error.code(), "invalid_frontmatter");
}
