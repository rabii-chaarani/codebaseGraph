use super::*;

mod control_wire;
mod custody_wire;
mod effect_guards;
mod search_wire;

#[test]
fn legacy_generation_advisory_scan_exceeds_one_hundred_entries() {
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).unwrap();
    let path = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "legacy-selection-{:032x}",
        u128::from_le_bytes(nonce)
    ));
    std::fs::create_dir(&path).unwrap();
    let active = path.join("gen-000-active");
    std::fs::create_dir(&active).unwrap();
    std::fs::write(active.join("graph.ldb"), b"active native graph").unwrap();
    let modern = path.join("gen-001-modern");
    std::fs::create_dir(&modern).unwrap();
    std::fs::write(modern.join(".generation-origin"), b"unknown origin bytes").unwrap();
    let unknown = path.join("unknown-state");
    std::fs::create_dir(&unknown).unwrap();
    std::fs::write(unknown.join("proof"), b"retain unknown state").unwrap();
    for index in 0..150 {
        std::fs::create_dir(path.join(format!("gen-legacy-{index:03}"))).unwrap();
    }
    let root =
        RootedDirectory::open_readonly_root(&path, locks::path_identity(&path).unwrap()).unwrap();
    for _ in 0..2 {
        let mut name = [0; 128];
        let mut len = 0;
        select_generation_name(
            &root,
            root.identity(),
            b"000-active",
            None,
            &mut name,
            &mut len,
            &|| false,
        )
        .unwrap();
        assert_eq!(&name[..len], b"gen-legacy-000");
    }
    assert_eq!(
        std::fs::read(active.join("graph.ldb")).unwrap(),
        b"active native graph"
    );
    assert_eq!(
        std::fs::read(modern.join(".generation-origin")).unwrap(),
        b"unknown origin bytes"
    );
    assert_eq!(
        std::fs::read(unknown.join("proof")).unwrap(),
        b"retain unknown state"
    );
    assert_eq!(std::fs::read_dir(&path).unwrap().count(), 153);
    let visited = std::cell::Cell::new(0);
    let mut name = [0; 128];
    let mut len = 0;
    let error = select_generation_name(
        &root,
        root.identity(),
        b"000-active",
        None,
        &mut name,
        &mut len,
        &|| {
            visited.set(visited.get() + 1);
            visited.get() == 4
        },
    )
    .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Interrupted);
    assert_eq!(visited.get(), 4);
    assert_eq!(std::fs::read_dir(&path).unwrap().count(), 153);
    drop(root);
    std::fs::remove_dir_all(path).unwrap();
}
