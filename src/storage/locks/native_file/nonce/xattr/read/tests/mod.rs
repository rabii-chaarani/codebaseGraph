use super::super::write;
use super::created_file_nonce;
use crate::storage::locks::rooted_directory_tests::Fixture;

#[test]
fn created_file_nonce_requires_the_complete_attribute() {
    let fixture = Fixture::new();
    let root = fixture.anchor();
    let file = root.create_new(b"attribute").unwrap();
    let mut nonce = [0; 32];
    getrandom::fill(&mut nonce).unwrap();

    assert!(created_file_nonce(&file).unwrap().is_none());
    write::store(&file, &nonce[..31], libc::XATTR_CREATE).unwrap();
    assert!(created_file_nonce(&file).unwrap().is_none());
    write::store(&file, &nonce, libc::XATTR_REPLACE).unwrap();
    assert_eq!(created_file_nonce(&file).unwrap(), Some(nonce));
}
