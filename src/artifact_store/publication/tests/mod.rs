use super::*;
#[test]
fn comparison_rewinds_before_reading() {
    let mut left = std::io::Cursor::new(b"ab");
    let mut right = std::io::Cursor::new(b"cb");
    left.set_position(2);
    right.set_position(2);
    assert!(!contents::equal_contents(left, right).unwrap());
}
#[test]
fn only_a_missing_receipt_permits_attestation() {
    assert!(attest::absent(Err(std::io::ErrorKind::NotFound.into())));
    assert!(!attest::absent(Err(
        std::io::ErrorKind::PermissionDenied.into()
    )));
}
#[test]
fn temporary_name_includes_key_and_nonce() {
    use std::fmt::Write;
    let mut nonce = [0; 32];
    getrandom::fill(&mut nonce).unwrap();
    let mut expected = String::from(".tmp-ab-");
    for byte in nonce {
        write!(expected, "{byte:02x}").unwrap();
    }
    assert_eq!(temporary::name("ab", &nonce), expected);
}
#[test]
fn publication_requires_a_matching_partition_key() {
    assert!(!validate::matches("ab", None));
    assert!(!validate::matches("ab", Some("cd")));
    assert!(validate::matches("ab", Some("ab")));
}
