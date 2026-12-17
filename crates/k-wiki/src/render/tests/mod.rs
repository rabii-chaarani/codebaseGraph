use super::*;
#[test]
fn route_rejects_encoded_separators() {
    for bad in ["%2f", "%5C", "%2e%2E", "%00", "%f"] {
        assert!(decode::decode_segment(bad).is_err());
    }
    assert_eq!(decode::decode_segment("%C3%A9").unwrap(), "é");
}
#[test]
fn markdown_rewrites_and_sanitizes_links() {
    let links = HashMap::from([("old".into(), LinkTarget::href("/new"))]);
    let page =
        markdown::sanitize_markdown("[safe](old) <script>evil()</script>", &links, &[]).unwrap();
    assert!(page.contains("href=\"/new\""));
    assert!(!page.contains("evil"));
}
#[test]
fn navigation_escapes_label_and_target() {
    let item = LinkItem::new("<item>", "/?a&b");
    let panel = links::render_link_list_panel("Links", &[item]);
    assert!(panel.contains("&lt;item&gt;"));
    assert!(panel.contains("/?a&amp;b"));
}
#[test]
fn manifest_asset_preserves_output_and_pretty_json() {
    let m = RouteManifest::default();
    let route = RouteTarget {
        route: "/m".into(),
        output_path: "m".into(),
    };
    let a = manifest::manifest_asset(&m, route).unwrap();
    assert_eq!(a.bytes, serde_json::to_vec_pretty(&m).unwrap());
    assert_eq!(a.output_path, PathBuf::from("m"));
}
#[test]
fn empty_directory_title_uses_raw_path() {
    assert_eq!(directory_page::title("", "a/b"), "a/b");
    assert_eq!(directory_page::title("T", "a/b"), "T");
}
#[test]
fn empty_changes_have_no_rows() {
    assert_eq!(changes_page::rows(&BundleIndex::default()), "");
}
