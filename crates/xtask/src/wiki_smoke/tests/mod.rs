#[test]
fn wiki_preview_requires_its_announced_address() {
    assert_eq!(
        super::preview::address("Knowledge Wiki preview: http://127.0.0.1:1234\n").unwrap(),
        "127.0.0.1:1234"
    );
    assert!(super::preview::address("other: http://127.0.0.1:1234").is_err());
}
#[test]
fn repeated_install_requires_unchanged_and_verified() {
    use super::install::verify_repeat;
    assert!(
        verify_repeat(br#"{"action":"unchanged","verification":{"ok":true}}"#.to_vec()).is_ok()
    );
    assert!(verify_repeat(br#"{"action":"updated","verification":{"ok":true}}"#.to_vec()).is_err());
    assert!(
        verify_repeat(br#"{"action":"unchanged","verification":{"ok":false}}"#.to_vec()).is_err()
    );
}
