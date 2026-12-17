use super::*;
#[test]
fn route_rejects_encoded_separators() {
    for bad in ["%2f", "%5C", "%2e%2E", "%00", "%f"] {
        assert!(decode::decode_segment(bad).is_err());
    }
    assert_eq!(decode::decode_segment("%C3%A9").unwrap(), "é");
}
