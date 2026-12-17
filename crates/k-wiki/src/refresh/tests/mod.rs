use super::*;
#[test]
fn watch_paths_cannot_escape_and_use_normalized_separators() {
    assert_eq!(
        paths::normalize_repository_path(r"docs\.\guide.md").as_deref(),
        Some("docs/guide.md")
    );
    for path in ["../docs", "/root", "C:/docs", r"docs\..\src"] {
        assert_eq!(paths::normalize_repository_path(path), None);
    }
}
