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
fn check_noop(dir: &Path, files: Vec<SyntaxInput>) {
    let modified = || {
        fs::metadata(dir.join("active"))
            .unwrap()
            .modified()
            .unwrap()
    };
    let stamp = modified();
    check(dir, files, 0, false);
    assert_eq!(stamp, modified());
}

#[test]
fn incremental_matches_clean_and_pins_old_reader() {
    let dir = root();
    let a = input("a.rs", "fn first() {}");
    let b = input("b.rs", &a.source);
    check(&dir, vec![a.clone(), b.clone()], 1, true);
    let old = SyntaxSnapshot::open(&dir).unwrap();
    check_noop(&dir, vec![b.clone(), a]);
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
    let tree = object(&dir, "tree-");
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
#[test]
fn missing_frame_republishes_and_revalidates() {
    let dir = root();
    let a = input("a.rs", "fn a(){}");
    check(&dir, vec![a.clone()], 1, true);
    let frame = object(&dir, "tree-");
    fs::remove_file(frame).unwrap();
    assert!(SyntaxSnapshot::open(&dir).unwrap().tree("a.rs").is_err());
    let report = refresh_syntax(&dir, || Ok(vec![a])).unwrap();
    assert_eq!(report.parsed, 1);
    assert!(report.published);
    SyntaxSnapshot::open(&dir).unwrap().tree("a.rs").unwrap();
}

#[test]
fn failure_after_staging_preserves_previous_generation() {
    let dir = root();
    check(&dir, vec![input("old.rs", "fn old(){}")], 1, true);
    let prior = SyntaxSnapshot::open(&dir).unwrap();
    let mut bad = input("z.rs", "");
    bad.profile.language = "markdown".into();
    assert!(refresh_syntax(&dir, || Ok(vec![input("a.rs", "struct A;"), bad])).is_err());
    let reopened = SyntaxSnapshot::open(&dir).unwrap();
    assert_eq!(reopened.generation(), prior.generation());
    assert!(reopened.tree("old.rs").is_ok());
    check(&dir, vec![input("a.rs", "struct A;")], 1, true);
}

#[test]
fn rejects_out_of_range_and_unsorted_kind_postings() {
    let dir = root();
    check(
        &dir,
        vec![input("a.rs", "fn a(){}"), input("b.rs", "fn b(){}")],
        2,
        true,
    );
    let mut snapshot = SyntaxSnapshot::open(&dir).unwrap();
    for ids in [vec![2], vec![1, 0], vec![0, 0], vec![]] {
        snapshot.inventory.kinds.insert("function_item".into(), ids);
        assert!(snapshot.inventory.validate().is_err());
    }
}

fn object(dir: &Path, prefix: &str) -> PathBuf {
    fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.file_name().unwrap().to_str().unwrap().starts_with(prefix))
        .unwrap()
}

#[test]
fn failed_repair_does_not_make_an_unsynced_frame_reusable() {
    let dir = root();
    let a = input("a.rs", "fn a(){}");
    check(&dir, vec![a.clone()], 1, true);
    let path = object(&dir, "tree-");
    fs::remove_file(&path).unwrap();
    let mut bad = input("z.rs", "");
    bad.profile.language = "markdown".into();
    assert!(refresh_syntax(&dir, || Ok(vec![a.clone(), bad])).is_err());
    assert!(!path.exists());
    let report = refresh_syntax(&dir, || Ok(vec![a.clone()])).unwrap();
    assert!(report.published);
    assert!(SyntaxSnapshot::open(&dir).unwrap().tree("a.rs").is_ok());
    assert!(!refresh_syntax(&dir, || Ok(vec![a])).unwrap().published);
}

#[test]
fn missing_inventory_recovery_reserves_the_previous_reference() {
    let dir = root();
    let a = input("a.rs", "fn a(){}");
    check(&dir, vec![a.clone()], 1, true);
    let path = object(&dir, "generation-");
    fs::remove_file(&path).unwrap();
    assert!(SyntaxSnapshot::open(&dir).is_err());
    check(&dir, vec![a], 1, true);
    assert!(!path.exists());
    assert!(SyntaxSnapshot::open(&dir).unwrap().tree("a.rs").is_ok());
}

#[test]
fn d08_syntax_receipts_open_offline_without_a_refresh() {
    // Verbatim 7ec50e9 publication of prior.rs containing "fn legacy() {}\n".
    let path = root();
    fs::write(
        path.join("active"),
        include_bytes!("fixtures/d08-active.bin"),
    )
    .unwrap();
    fs::write(
        path.join("generation-5def3d8a157094400d428f780ce3e23ec79c56ea90a2a7a9e429077d4b045fe4-0"),
        include_bytes!("fixtures/d08-inventory.json"),
    )
    .unwrap();
    fs::write(
        path.join("tree-8c9edcc84bc64c3102123a16b3f573c3af51b3400173e219d4c84bcd2f328058-0"),
        include_bytes!("fixtures/d08-tree.bin"),
    )
    .unwrap();
    let snapshot = SyntaxSnapshot::open(&path).unwrap();
    assert_eq!(snapshot.paths().collect::<Vec<_>>(), ["prior.rs"]);
    snapshot.tree("prior.rs").unwrap();
}
