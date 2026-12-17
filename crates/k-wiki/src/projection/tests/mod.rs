use super::*;
#[test]
fn ancestors_include_root_and_self() {
    assert_eq!(
        ancestors::ancestor_directories("/a/b/"),
        BTreeSet::from(["".to_owned(), "a".to_owned(), "a/b".to_owned()])
    );
}
