use super::*;
#[test]
fn invalid_utf8_preserves_source() {
    let d = read::decode("bad.md", vec![255]).unwrap_err();
    assert_eq!(d.code, "invalid_utf8");
    assert_eq!(d.source_path, "bad.md");
}
