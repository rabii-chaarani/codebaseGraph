#[test]
fn wiki_preview_requires_its_announced_address() {
    assert_eq!(
        super::preview::address("Knowledge Wiki preview: http://127.0.0.1:1234\n").unwrap(),
        "127.0.0.1:1234"
    );
    assert!(super::preview::address("other: http://127.0.0.1:1234").is_err());
}
