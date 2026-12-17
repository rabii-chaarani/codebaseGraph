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
