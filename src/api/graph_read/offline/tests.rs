use crate::api::{
    parse_named_tree, refresh_syntax, syntax_context, syntax_enclosing, syntax_search, NamedTree,
    SyntaxHit, SyntaxInput, SyntaxRelation::*, SyntaxSearch, SyntaxSnapshot,
};
use crate::protocol::LanguageProfile;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn input(path: &str, source: &str) -> SyntaxInput {
    SyntaxInput {
        source: source.into(),
        path: path.into(),
        fingerprint: [7; 32],
        profile: LanguageProfile {
            language: "rust".into(),
            grammar_package: "tree_sitter_rust".into(),
            grammar_version: "tree_sitter_rust@0.24.2".into(),
            suffixes: vec![],
            root_node_types: vec!["source_file".into()],
        },
    }
}
fn publish(dir: &Path, files: Vec<SyntaxInput>) -> SyntaxSnapshot {
    refresh_syntax(dir, || Ok(files)).unwrap();
    SyntaxSnapshot::open(dir).unwrap()
}
fn fixture(files: Vec<SyntaxInput>) -> (PathBuf, SyntaxSnapshot) {
    let dir = crate::test_paths::unique_temp_dir("offline");
    fs::create_dir(&dir).unwrap();
    let snapshot = publish(&dir, files);
    (dir, snapshot)
}
fn all(path: &str) -> SyntaxSearch<'_> {
    SyntaxSearch {
        path: Some(path),
        ..Default::default()
    }
}

#[test]
fn ranks_globally_then_by_path_and_ordinal() {
    let src = "fn xdog(){} fn dogma(){} fn dog(){}";
    let (_, s) = fixture(vec![input("z.rs", src), input("a.rs", src)]);
    let query = SyntaxSearch {
        keyword: Some("dog"),
        kind: Some("identifier"),
        ..Default::default()
    };
    let hits = syntax_search(&s, query, 6).unwrap();
    assert!(!hits.truncated);
    compare_ranks(&hits.nodes);
    let short = syntax_search(&s, query, 1).unwrap();
    assert!(short.truncated);
    assert_eq!(short.nodes, hits.nodes[..1]);
    let exact = SyntaxSearch {
        label: Some("dog"),
        ..all("z.rs")
    };
    assert_eq!(syntax_search(&s, exact, 2).unwrap().nodes, hits.nodes[1..2]);
}

#[test]
fn direct_walk_matches_positions_and_navigation() {
    let file = input(
        "src/é.rs",
        "fn café(x:i32) {\r\n let z = x + 1;\n}\nfn broken( {}",
    );
    let direct = parse_named_tree(&file.source, &file.profile).unwrap();
    let (_, s) = fixture(vec![file]);
    let hits = syntax_search(&s, all("src/é.rs"), 1000).unwrap();
    assert_eq!(hits.nodes.len(), direct.nodes.len());
    for (i, n) in direct.nodes.iter().enumerate() {
        let hit = &hits.nodes[i];
        assert_eq!(hit.id.ordinal, i);
        assert_eq!(
            (hit.kind, hit.field, &hit.bytes, &hit.lines),
            (n.kind, n.field, &n.bytes, &n.lines)
        );
        assert_eq!(hit.preview, n.preview);
        check_links(&s, &direct, &hits.nodes, i);
    }
}

#[test]
fn enclosing_and_siblings_obey_bounds() {
    let src = "fn a() {} fn b() {} fn c() {}";
    let (_, s) = fixture(vec![input("f.rs", src)]);
    let id = syntax_enclosing(&s, "f.rs", 3).unwrap().unwrap().id;
    let parent = syntax_context(&s, &id, Parent, 1).unwrap().nodes.remove(0);
    assert_eq!(parent.kind, "function_item");
    let siblings = syntax_context(&s, &parent.id, Siblings, 1).unwrap();
    assert!(siblings.truncated);
    assert_eq!(siblings.nodes[0].bytes.start, 10);
    let chain = syntax_context(&s, &id, Ancestors, 2).unwrap();
    assert_eq!(chain.nodes[0], parent);
    assert_eq!(chain.nodes[1].id.ordinal, 0);
    assert!(!chain.truncated);
    assert!(syntax_enclosing(&s, "f.rs", src.len()).unwrap().is_none());
    assert!(syntax_enclosing(&s, "f.rs", src.len() + 1).is_err());
}

#[test]
fn held_reader_survives_edits_and_rename() {
    let a = input("old.rs", "fn old(){}");
    let (dir, old) = fixture(vec![a.clone()]);
    let mut id = syntax_search(&old, all("old.rs"), 1)
        .unwrap()
        .nodes
        .remove(0)
        .id;
    let edited = publish(&dir, vec![input("old.rs", "fn new(){}")]);
    assert!(syntax_context(&edited, &id, Parent, 1).is_err());
    let renamed = publish(&dir, vec![input("new.rs", &a.source)]);
    assert!(syntax_context(&renamed, &id, Children, 1).is_err());
    assert_eq!(
        syntax_context(&old, &id, Current, 1).unwrap().nodes[0].id,
        id
    );
    id.ordinal = usize::MAX;
    assert!(syntax_context(&old, &id, Current, 1).is_err());
}
#[test]
fn rejects_bad_requests() {
    let (_, s) = fixture(vec![input("a.rs", "fn alpha(){}")]);
    let query = all("a.rs");
    for limit in [0, 1001] {
        assert!(syntax_search(&s, query, limit).is_err());
    }
    assert!(syntax_search(&s, SyntaxSearch::default(), 1).is_err());
    assert!(syntax_search(
        &s,
        SyntaxSearch {
            label: Some("  "),
            ..query
        },
        1
    )
    .is_err());
}
#[test]
fn propagates_late_damage() {
    let (dir, _) = fixture(vec![input("a.rs", "fn alpha(){}")]);
    let query = all("a.rs");
    let existing: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|f| f.path())
        .collect();
    let next = publish(
        &dir,
        vec![input("a.rs", "fn alpha(){}"), input("b.rs", "fn beta(){}")],
    );
    for f in fs::read_dir(&dir).unwrap().flatten() {
        if !existing.contains(&f.path()) && f.file_name().to_string_lossy().starts_with("tree-") {
            fs::write(f.path(), b"bad").unwrap();
        }
    }
    assert!(syntax_search(&next, query, 1).is_ok());
    assert!(syntax_search(
        &next,
        SyntaxSearch {
            kind: Some("identifier"),
            ..Default::default()
        },
        1
    )
    .is_err());
}

fn compare_ranks(nodes: &[SyntaxHit]) {
    let labels: Vec<_> = nodes
        .iter()
        .map(|n| (n.id.path.as_str(), n.preview.as_deref().unwrap()))
        .collect();
    assert_eq!(
        labels,
        [
            ("a.rs", "dog"),
            ("z.rs", "dog"),
            ("a.rs", "dogma"),
            ("z.rs", "dogma"),
            ("a.rs", "xdog"),
            ("z.rs", "xdog")
        ]
    );
}

fn check_links(s: &SyntaxSnapshot, direct: &NamedTree, hits: &[SyntaxHit], i: usize) {
    let hit = &hits[i];
    let children: Vec<_> = hits
        .iter()
        .filter(|h| direct.nodes[h.id.ordinal].parent == Some(i))
        .cloned()
        .collect();
    assert_eq!(children.len(), hit.child_count);
    assert_eq!(
        syntax_context(s, &hit.id, Children, 1000).unwrap().nodes,
        children
    );
    let parent = direct.nodes[i].parent.map(|p| &hits[p]);
    assert_eq!(
        syntax_context(s, &hit.id, Parent, 1).unwrap().nodes.first(),
        parent
    );
}

#[test]
fn concurrent_readers_retain_independent_pinned_generations() {
    use std::sync::mpsc::channel;
    use std::time::Duration;
    let (dir, initial) = fixture(vec![input("a.rs", "fn alpha(){}")]);
    let (ready, ready_rx) = channel();
    std::thread::scope(|scope| {
        let mut releases = Vec::new();
        for _ in 0..4 {
            let (release, released) = channel();
            releases.push(release);
            let ready = ready.clone();
            let dir = &dir;
            let generation = initial.generation();
            scope.spawn(move || {
                check_reader(dir, generation, ready, released);
            });
        }
        for _ in 0..4 {
            ready_rx.recv_timeout(Duration::from_secs(30)).unwrap();
        }
        publish(&dir, vec![input("a.rs", "fn beta(){}")]);
        for release in releases {
            release.send(()).unwrap();
        }
    });
}

fn check_reader(
    dir: &std::path::Path,
    generation: [u8; 32],
    ready: std::sync::mpsc::Sender<()>,
    released: std::sync::mpsc::Receiver<()>,
) {
    use std::time::Duration;
    let old = SyntaxSnapshot::open(dir).unwrap();
    assert_eq!(old.generation(), generation);
    let query = SyntaxSearch {
        label: Some("alpha"),
        ..all("a.rs")
    };
    let first = syntax_search(&old, query, 1).unwrap().nodes;
    assert_eq!(first.len(), 1);
    ready.send(()).unwrap();
    released.recv_timeout(Duration::from_secs(30)).unwrap();
    assert_eq!(syntax_search(&old, query, 1).unwrap().nodes, first);
    drop(old);
    let new = SyntaxSnapshot::open(dir).unwrap();
    assert_ne!(new.generation(), generation);
    assert!(syntax_search(&new, query, 1).unwrap().nodes.is_empty());
}
