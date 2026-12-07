use super::*;
use crate::storage::layout::generation::managed_generation_id;
use crate::storage::maintenance::lifecycle::admission::tests::Fixture;
use std::fs;

#[test]
fn native_cache_unlink_refuses_a_new_shard_even_if_the_key_directory_survives() {
    let fixture = Fixture::new();
    let root = &fixture.target.repository_root;
    let key = key_name([0x56; 32]);
    let key_text = std::str::from_utf8(&key).unwrap();
    let shard_path = root.join(&key_text[..2]);
    let key_path = shard_path.join(key_text);
    fs::create_dir_all(&key_path).unwrap();
    let original_shard = Some(locks::path_identity(&shard_path).unwrap());
    let original_key = Some(locks::path_identity(&key_path).unwrap());
    let directory =
        RootedDirectory::open_readonly_root(root, locks::path_identity(root).unwrap()).unwrap();
    assert!(
        open_cache_under_guard(&directory, &key, original_shard, original_key)
            .unwrap()
            .is_some()
    );

    let displaced = root.join(managed_generation_id());
    fs::rename(&shard_path, &displaced).unwrap();
    fs::create_dir(&shard_path).unwrap();
    fs::rename(displaced.join(key_text), &key_path).unwrap();
    assert_eq!(Some(locks::path_identity(&key_path).unwrap()), original_key);
    assert!(
        matches!(
            open_cache_under_guard(&directory, &key, original_shard, original_key),
            Err(FixedControlError::Invalid(FixedControlProblem::Changed))
        ),
        "the original child cannot authorize unlinking under a replacement shard"
    );
}
