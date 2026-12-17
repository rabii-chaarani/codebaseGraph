#[test]
fn checksums_accept_uppercase_but_reject_duplicate_names() {
    let digest = "AB".repeat(32);
    let line = format!("{digest}  k-wiki");
    let parsed = super::checksums::parse(&line).unwrap();
    assert_eq!(parsed["k-wiki"], digest.to_ascii_lowercase());
    assert!(super::checksums::parse(&format!("{line}\n{line}")).is_err());
}
