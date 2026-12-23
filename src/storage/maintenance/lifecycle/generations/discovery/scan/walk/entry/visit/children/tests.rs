use super::*;
use crate::storage::locks::path_identity;
use crate::storage::maintenance::lifecycle::generation_gate::names::resource::resource_name_for;

#[test]
fn registered_manifest_lock_is_known_but_near_matches_are_not() {
    let fixture = tempfile::tempdir().unwrap();
    let path = fixture.path();
    let directory =
        RootedDirectory::open_readonly_root(path, path_identity(path).unwrap()).unwrap();
    let classify = || {
        let (mut unknown, mut complete) = (0, true);
        inspect(&directory, &mut unknown, &mut complete).unwrap();
        (unknown, complete)
    };
    let write = |basename| {
        let lock = String::from_utf8(resource_name_for(basename).to_vec()).unwrap();
        std::fs::write(path.join(lock), []).unwrap();
    };
    write(b"graph.ldb");
    write(b"manifest.json");
    assert_eq!(classify(), (0, true));
    write(b"manifest.json.bak");
    assert_eq!(classify(), (1, false));
}
