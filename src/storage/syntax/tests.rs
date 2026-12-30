use crate::api::{refresh_syntax, SyntaxInput, SyntaxSnapshot};
use crate::protocol::LanguageProfile;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    let path = crate::test_paths::unique_temp_dir("syntax-store");
    fs::create_dir(&path).unwrap();
    path
}
fn input(path: &str, source: &str) -> SyntaxInput {
    SyntaxInput {
        path: path.into(),
        source: source.into(),
        fingerprint: [1; 32],
        profile: LanguageProfile {
            language: "rust".into(),
            grammar_package: String::new(),
            grammar_version: String::new(),
            suffixes: vec![],
            root_node_types: vec![],
            capture_mappings: vec![],
        },
    }
}
fn check(path: &Path, files: Vec<SyntaxInput>, parses: usize, published: bool) {
    let report = refresh_syntax(path, || Ok(files.clone())).unwrap();
    assert_eq!((report.parsed, report.published), (parses, published));
    let control = root();
    let clean = refresh_syntax(&control, || Ok(files)).unwrap();
    assert_eq!(clean.generation, report.generation);
    fs::remove_dir_all(control).unwrap();
}
#[test]
fn incremental_matches_clean_and_pins_old_reader() {
    let dir = root();
    let a = input("a.rs", "fn first() {}");
    let b = input("b.rs", &a.source);
    check(&dir, vec![a.clone(), b.clone()], 1, true);
    let old = SyntaxSnapshot::open(&dir).unwrap();
    let stamp = fs::metadata(dir.join("active"))
        .unwrap()
        .modified()
        .unwrap();
    check(&dir, vec![b.clone(), a], 0, false);
    assert_eq!(
        stamp,
        fs::metadata(dir.join("active"))
            .unwrap()
            .modified()
            .unwrap()
    );
    let mut c = input("c.rs", &b.source);
    check(&dir, vec![c.clone(), b], 0, true);
    check(&dir, vec![c.clone()], 0, true);
    c.source = "struct New;".into();
    check(&dir, vec![c.clone()], 1, true);
    c.fingerprint = [2; 32];
    check(&dir, vec![c], 1, true);
    assert!(old
        .tree("a.rs")
        .unwrap()
        .tree
        .nodes
        .iter()
        .any(|n| n.kind == "function_item"));
    let current = SyntaxSnapshot::open(&dir).unwrap();
    assert!(current.tree("a.rs").is_err());
    assert_eq!(current.paths_for_kind("struct_item"), ["c.rs"]);
    check(&dir, vec![], 0, true);
    assert!(current.tree("c.rs").is_ok());
}
#[test]
fn invalid_or_failed_inputs_leave_active_unchanged() {
    let dir = root();
    let a = input("a.rs", "fn a(){}");
    check(&dir, vec![a.clone()], 1, true);
    let active = fs::read(dir.join("active")).unwrap();
    for path in [
        "",
        "/a",
        "../escape",
        "a/./b",
        "a//b",
        "a/",
        "C:/a",
        "a\\b",
        "a.rs",
    ] {
        assert!(refresh_syntax(&dir, || Ok(vec![a.clone(), input(path, "")])).is_err());
    }
    assert!(refresh_syntax(&dir, || Err(std::io::Error::other("interrupted").into())).is_err());
    assert_eq!(fs::read(dir.join("active")).unwrap(), active);
    fs::write(dir.join("active"), b"unknown").unwrap();
    assert!(refresh_syntax(&dir, || Ok(vec![])).is_err());
    assert_eq!(fs::read(dir.join("active")).unwrap(), b"unknown");
}
#[test]
fn damaged_frame_fails_closed_and_rebuild_preserves_bytes() {
    let dir = root();
    let a = input("a.rs", "fn a(){}");
    check(&dir, vec![a.clone()], 1, true);
    let reader = SyntaxSnapshot::open(&dir).unwrap();
    let tree = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("tree-")
        })
        .unwrap();
    fs::write(&tree, b"corrupt").unwrap();
    assert!(reader.tree("a.rs").is_err());
    let report = refresh_syntax(&dir, || Ok(vec![a])).unwrap();
    assert!(report.published);
    assert_eq!(report.parsed, 1);
    assert_eq!(fs::read(tree).unwrap(), b"corrupt");
    SyntaxSnapshot::open(&dir).unwrap().tree("a.rs").unwrap();
}
#[test]
fn concurrent_identical_writers_publish_once() {
    let dir = root();
    let results = std::thread::scope(|s| {
        let workers: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| refresh_syntax(&dir, || Ok(vec![input("a.rs", "fn a(){}")])).unwrap())
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(results.iter().filter(|r| r.published).count(), 1);
    assert_eq!(results.iter().map(|r| r.parsed).sum::<usize>(), 1);
    check(&dir, vec![input("a.rs", "fn a(){}")], 0, false);
}
