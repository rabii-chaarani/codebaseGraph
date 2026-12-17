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
#[test]
fn reserved_log_targets_parent_even_without_directory_entry() {
    let ids = BTreeSet::new();
    let t = resolution::resolve_target_path("kb", "guides", "log.md", &ids, &ids).unwrap();
    assert_eq!(t.route_id(), directory_route_id("kb", "guides"));
}
