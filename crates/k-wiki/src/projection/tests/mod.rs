use super::*;
#[test]
fn ancestors_include_root_and_self() {
    assert_eq!(
        ancestors::ancestor_directories("/a/b/"),
        BTreeSet::from(["".to_owned(), "a".to_owned(), "a/b".to_owned()])
    );
}
#[test]
fn mismatched_hash_identifies_bundle() {
    let err = integrity::verify_hash("content", "abc", "bad", "expected").unwrap_err();
    assert!(err
        .to_string()
        .contains("content hash mismatch for bundle abc"));
}
#[test]
fn pointer_matches_issued_token() {
    let token = ProjectionStore::default().begin_generation();
    let pointer = generation::pointer(&token);
    assert_eq!(pointer.generation_id, token.generation_id);
    assert_eq!(pointer.sequence, token.sequence);
}
