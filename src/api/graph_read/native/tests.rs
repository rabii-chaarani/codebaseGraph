use crate::api::{
    refresh_syntax, syntax_context, QueryIssue, SyntaxInput, SyntaxQuery, SyntaxQuerySession,
    SyntaxRelation, SyntaxSnapshot,
};
use crate::protocol::LanguageProfile;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const SOURCE: &str = "fn abc(x:i32) { abc(x); } fn xyz() {}";
const PATTERN: &str = "(function_item name: (identifier) @name)";
fn fixture(paths: &[&str]) -> (PathBuf, SyntaxSnapshot) {
    let root = crate::test_paths::unique_temp_dir("patterns");
    fs::create_dir_all(root.join("store")).unwrap();
    let mut inputs = vec![];
    for path in paths {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, SOURCE).unwrap();
        inputs.push(SyntaxInput {
            path: path.to_string(),
            source: SOURCE.into(),
            fingerprint: [6; 32],
            profile: LanguageProfile {
                language: "rust".into(),
                grammar_version: "0.24.2".into(),
                grammar_package: "tree_sitter_rust".into(),
                suffixes: vec![],
                root_node_types: vec![],
                capture_mappings: vec![],
            },
        });
    }
    refresh_syntax(&root.join("store"), || Ok(inputs)).unwrap();
    let snapshot = SyntaxSnapshot::open(&root.join("store")).unwrap();
    (root, snapshot)
}
fn request<'a>(query: &'a str, cancelled: &'a AtomicBool) -> SyntaxQuery<'a> {
    SyntaxQuery {
        language: "rust",
        fingerprint: [6; 32],
        query,
        path: None,
        limit: 100,
        deadline: Instant::now() + Duration::from_secs(10),
        cancelled,
    }
}
#[test]
fn returns_grouped_native_captures_and_offline_ids() {
    let (root, s) = fixture(&["z.rs", "é/a.rs"]);
    let mut session = SyntaxQuerySession::new(&s, &root, 1 << 20).unwrap();
    let flag = AtomicBool::new(false);
    let query = r#"((function_item "fn" @kw name: (identifier) @name) @item (#eq? @name "abc"))"#;
    let result = session.execute(request(query, &flag)).unwrap();
    assert!(result.complete);
    assert_eq!(result.matches.len(), 2);
    assert_eq!(result.matches[0].path, "z.rs");
    let caps = &result.matches[1].captures;
    assert_eq!(
        caps.iter().map(|c| c.capture.as_str()).collect::<Vec<_>>(),
        ["item", "kw", "name"]
    );
    assert!(caps[1].id.is_none());
    assert_eq!(caps[2].field, Some("name"));
    let id = caps[2].id.as_ref().unwrap();
    let hit = syntax_context(&s, id, SyntaxRelation::Current, 1).unwrap();
    assert_eq!(hit.nodes[0].preview.as_deref(), Some("abc"));
}
fn with_pair(check: impl FnOnce(PathBuf, &SyntaxSnapshot, SyntaxQuerySession<'_>, AtomicBool)) {
    let (root, s) = fixture(&["a.rs", "b.rs"]);
    let session = SyntaxQuerySession::new(&s, &root, 1 << 20).unwrap();
    check(root, &s, session, AtomicBool::new(false))
}
#[test]
fn cache_cannot_mask_changed_or_missing_source() {
    with_pair(|root, _, mut session, flag| {
        let req = request(PATTERN, &flag);
        assert!(session.execute(req).unwrap().complete);
        assert!(session.cache_stats().hits >= 1);
        fs::write(root.join("a.rs"), "fn stale(){}").unwrap();
        fs::remove_file(root.join("b.rs")).unwrap();
        let result = session.execute(req).unwrap();
        assert!(!result.complete);
        assert!(result.matches.is_empty());
        assert_eq!(result.issues["a.rs"], QueryIssue::Changed);
        assert_eq!(result.issues["b.rs"], QueryIssue::Unavailable);
    });
}
#[test]
fn validates_limits_grammar_and_interrupts() {
    let (root, s) = fixture(&["a.rs"]);
    let mut session = SyntaxQuerySession::new(&s, &root, 1).unwrap();
    let flag = AtomicBool::new(false);
    let req = request(PATTERN, &flag);
    for limit in [0, 1001] {
        assert!(session.execute(SyntaxQuery { limit, ..req }).is_err());
    }
    let response = session.execute(SyntaxQuery { limit: 1, ..req }).unwrap();
    assert!(response.truncated && !response.complete);
    assert_eq!(session.cache_stats().bytes, 0);
    let wrong = session
        .execute(SyntaxQuery {
            fingerprint: [9; 32],
            ..req
        })
        .unwrap();
    assert_eq!(wrong.issues["a.rs"], QueryIssue::Incompatible);
    assert!(session
        .execute(SyntaxQuery {
            deadline: Instant::now(),
            ..req
        })
        .is_err());
    flag.store(true, Ordering::Relaxed);
    assert!(session.execute(req).is_err());
}
#[test]
fn rejects_unsupported_and_invalid_patterns_with_locations() {
    let (root, s) = fixture(&[]);
    let mut session = SyntaxQuerySession::new(&s, &root, 0).unwrap();
    let flag = AtomicBool::new(false);
    for pattern in [
        "(not_a_kind)",
        "((identifier) @id (#bogus? @id))",
        "((identifier) @id (#set! foo))",
        "((identifier) @id (#eq? @id))",
    ] {
        let error = session
            .execute(request(pattern, &flag))
            .unwrap_err()
            .to_string();
        assert!(error.contains("1:"), "{error}");
    }
}
#[cfg(unix)]
#[test]
fn refuses_redirected_parent_even_when_content_matches() {
    let (root, s) = fixture(&["src/a.rs"]);
    fs::rename(root.join("src"), root.join("other")).unwrap();
    std::os::unix::fs::symlink("other", root.join("src")).unwrap();
    let mut session = SyntaxQuerySession::new(&s, &root, 0).unwrap();
    let result = session
        .execute(request(PATTERN, &AtomicBool::new(false)))
        .unwrap();
    assert_eq!(result.issues["src/a.rs"], QueryIssue::Unavailable);
    assert!(!result.complete && result.matches.is_empty());
}

#[test]
fn repeated_captures_and_exact_limit_preserve_native_order() {
    with_pair(|_, _, mut session, flag| {
        let query = "(function_item name: (identifier) @id @id)";
        let result = session
            .execute(SyntaxQuery {
                path: Some("b.rs"),
                limit: 2,
                ..request(query, &flag)
            })
            .unwrap();
        assert!(result.complete && !result.truncated);
        assert_eq!(result.matches.len(), 2);
        for group in result.matches {
            assert_eq!(group.path, "b.rs");
            assert_eq!(group.captures.len(), 2);
            assert_eq!(group.captures[0].id, group.captures[1].id);
        }
    });
}

#[test]
// Integration with the internal execution phases tests the recheck without timing races.
fn edit_after_cursor_discards_only_the_changed_file() {
    with_pair(|root, s, mut session, flag| {
        let req = request(PATTERN, &flag);
        let control = super::Control::new(req.deadline, &flag);
        let pattern = super::Pattern::compile(req.language, req.query).unwrap();
        let mut run = super::execute::Run::new(req, control, pattern);
        for file in s.indexed_files() {
            run.visit(&mut session, file).unwrap();
        }
        fs::write(root.join("a.rs"), "fn changed(){}").unwrap();
        let result = run.finish(&session.sources).unwrap();
        assert!(!result.complete);
        assert_eq!(result.issues["a.rs"], QueryIssue::Changed);
        assert_eq!(result.matches.len(), 2);
        assert!(result.matches.iter().all(|m| m.path == "b.rs"));
    });
}
