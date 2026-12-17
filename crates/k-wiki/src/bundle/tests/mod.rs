use super::*;
#[test]
fn invalid_utf8_preserves_source() {
    let d = read::decode("bad.md", vec![255]).unwrap_err();
    assert_eq!(d.code, "invalid_utf8");
    assert_eq!(d.source_path, "bad.md");
}
#[test]
fn blank_type_is_invalid_but_blank_title_is_absent() {
    let mut d = vec![];
    let v = YamlValue::String(" ".into());
    assert_eq!(
        strings::parse_optional_string("a", None, "title", &v, &mut d),
        None
    );
    assert!(d.is_empty());
    assert_eq!(
        strings::parse_optional_string("a", None, "type", &v, &mut d),
        None
    );
    assert_eq!(d.len(), 1);
}
