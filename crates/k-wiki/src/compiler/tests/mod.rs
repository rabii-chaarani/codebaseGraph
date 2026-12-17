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
#[test]
fn heading_link_keeps_context_and_slug() {
    let parsed = markdown::parse_markdown("# [A B](x.md#Notes)");
    assert_eq!(parsed.headings[0].text, "A B");
    assert_eq!(parsed.links[0].context.as_deref(), Some("A B"));
    assert_eq!(parsed.links[0].fragment.as_deref(), Some("notes"));
}
