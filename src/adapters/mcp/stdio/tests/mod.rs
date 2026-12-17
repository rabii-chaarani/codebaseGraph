use super::*;
#[test]
fn framed_body_stops_before_next_message() {
    let mut input = &b"Extra: value\r\n\r\n{}next"[..];
    assert_eq!(frame::read_body(&mut input, 2).unwrap(), b"{}");
    assert_eq!(input, b"next");
}
