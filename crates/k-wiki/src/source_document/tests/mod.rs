use super::*;
#[test]
fn exact_crlf_and_missing_delimiters_keep_locations() {
    assert!(delimiter("---\r\n"));
    assert!(!delimiter("--- \n"));
    let doc = split_frontmatter("---\r\nx: é\r\n---\r\nbody");
    assert_eq!((doc.body_start_line, doc.body), (4, "body"));
    assert_eq!(doc.frontmatter, Some("x: é\r\n"));
    let missing = split_frontmatter("---\nx");
    assert!(missing.missing_closing_delimiter);
    assert_eq!(missing.body_start_line, 3);
}
