use super::*;
#[test]
fn relative_links_cannot_escape_the_root() {
    assert!(matches!(
        targets::normalize_link_path("a", "../../bad"),
        Err(ResolvePathError::Traversal)
    ));
    assert_eq!(
        targets::normalize_link_path("a", "../b").ok().as_deref(),
        Some("b")
    );
}
