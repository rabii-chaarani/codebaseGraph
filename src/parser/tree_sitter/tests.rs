mod comparison;
mod grammars;

use crate::api::parse_named_tree;
use crate::error::NativeError;
use crate::protocol::LanguageProfile;

fn profile(language: &str) -> LanguageProfile {
    LanguageProfile {
        language: language.into(),
        suffixes: vec![],
        grammar_package: String::new(),
        grammar_version: String::new(),
        root_node_types: vec![],
        capture_mappings: vec![],
    }
}

#[test]
fn rejects_unsupported_languages() {
    for language in ["markdown", "mdx", "unknown"] {
        assert!(matches!(
            parse_named_tree("", &profile(language)),
            Err(NativeError::Unsupported(_))
        ));
    }
}

#[test]
fn keeps_flat_storage_for_deep_trees() {
    let source = format!("{}0{}", "[".repeat(8000), "]".repeat(8000));
    let tree = parse_named_tree(&source, &profile("javascript")).unwrap();
    assert_eq!(tree.nodes.len(), 8003);
    assert!(tree.nodes.iter().all(|n| n.subtree_end == 8003));
}

#[test]
fn bounds_preview_at_scalar_boundary() {
    let source = format!("let {} = 1;", "é".repeat(300));
    let tree = parse_named_tree(&source, &profile("javascript")).unwrap();
    assert_eq!(tree.nodes[0].preview, None);
    let id = tree.nodes.iter().find(|n| n.kind == "identifier").unwrap();
    assert_eq!(id.preview, Some("é".repeat(160)));
    assert_eq!(id.bytes, 4..604);
}

#[test]
fn explicit_document_formats_cannot_select_a_native_package() {
    for language in ["markdown", "mdx"] {
        let mut config = profile(language);
        config.grammar_package = "tree_sitter_rust".into();
        assert!(matches!(
            parse_named_tree("fn example() {}", &config),
            Err(NativeError::Unsupported(_))
        ));
    }
}

#[test]
fn conflicting_language_and_package_are_rejected_by_named_api() {
    for (language, package) in [
        ("rust", "tree_sitter_javascript"),
        ("javascript", "tree_sitter_rust"),
    ] {
        let mut config = profile(language);
        config.grammar_package = package.into();
        assert!(matches!(
            parse_named_tree("fn example() {}", &config),
            Err(NativeError::Unsupported(_))
        ));
    }
}

#[test]
fn wide_trees_keep_bounded_stack_and_exclusive_subtrees() {
    let source = format!("f({});", vec!["a"; 8_000].join(","));
    let tree = parse_named_tree(&source, &profile("javascript")).unwrap();
    assert!(tree.nodes.len() > 8_000);
    assert_eq!(tree.nodes[0].subtree_end, tree.nodes.len());
    assert!(tree
        .nodes
        .iter()
        .enumerate()
        .all(|(i, node)| { node.subtree_end > i && node.subtree_end <= tree.nodes.len() }));
}
