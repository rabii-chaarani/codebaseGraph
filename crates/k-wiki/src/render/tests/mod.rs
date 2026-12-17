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
