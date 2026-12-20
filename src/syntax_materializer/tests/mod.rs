use super::*;
use serde_json::json;
use serde_json::Value;
use std::collections::BTreeMap;

#[test]
fn syntax_materializer_builds_python_class_and_method_rows() {
    let root = syntax_node(
        "module",
        "class Service:\n    def handle(self):\n        return call()\n",
        vec![syntax_node(
            "class_definition",
            "class Service:\n    def handle(self):\n        return call()",
            vec![syntax_node(
                "function_definition",
                "def handle(self):\n        return call()",
                Vec::new(),
                &[("name", json!("handle"))],
            )],
            &[("name", json!("Service"))],
        )],
        &[],
    );

    let rows = build_syntax_tree_graph_rows(meta("python", "pkg/service.py"), &root).unwrap();
    assert!(rows
        .nodes
        .iter()
        .any(|node| node.table == "Class" && node.label == "Service"));
    assert!(rows.nodes.iter().any(|node| node.label.contains("handle")));
    assert!(rows.edges.iter().any(|edge| edge.edge_type == "Defines"));
}

#[test]
fn syntax_materializer_builds_rust_function_rows() {
    let root = syntax_node(
        "source_file",
        "fn handle() { call(); }",
        vec![syntax_node(
            "function_item",
            "fn handle() { call(); }",
            Vec::new(),
            &[("name", json!("handle"))],
        )],
        &[],
    );

    let rows = build_syntax_tree_graph_rows(meta("rust", "src/lib.rs"), &root).unwrap();
    assert!(rows
        .nodes
        .iter()
        .any(|node| node.table == "Function" && node.label == "handle"));
}

#[test]
fn syntax_materializer_builds_go_function_rows() {
    let root = syntax_node(
        "source_file",
        "package main\nfunc Handle() { Call() }\n",
        vec![syntax_node(
            "function_declaration",
            "func Handle() { Call() }",
            Vec::new(),
            &[("name", json!("Handle"))],
        )],
        &[],
    );

    let rows = build_syntax_tree_graph_rows(meta("go", "main.go"), &root).unwrap();
    assert!(rows
        .nodes
        .iter()
        .any(|node| node.table == "Function" && node.label == "Handle"));
}

#[test]
fn syntax_materializer_builds_empty_module_tree() {
    let root = syntax_node("module", "", Vec::new(), &[]);

    let rows = build_syntax_tree_graph_rows(meta("python", "empty.py"), &root).unwrap();
    assert!(rows
        .nodes
        .iter()
        .any(|node| node.table == "Module" && node.path == "empty.py"));
}

#[test]
fn syntax_materializer_deduplicates_repeated_nodes() {
    let duplicate = syntax_node(
        "function_definition",
        "def same():\n    pass",
        Vec::new(),
        &[("name", json!("same"))],
    );
    let root = syntax_node(
        "module",
        "def same():\n    pass\ndef same():\n    pass\n",
        vec![duplicate.clone(), duplicate],
        &[],
    );

    let native = build_syntax_tree_graph_rows(meta("python", "pkg/dupe.py"), &root).unwrap();

    assert_eq!(
        native
            .nodes
            .iter()
            .filter(|node| node.table == "Function" && node.label == "same")
            .count(),
        1
    );
}

#[test]
fn syntax_materializer_manifest_ids_remain_stable() {
    let root = syntax_node(
        "module",
        "import os\nVALUE = call()\n",
        vec![
            syntax_node(
                "import_statement",
                "import os",
                Vec::new(),
                &[("module", json!("os"))],
            ),
            syntax_node(
                "assignment",
                "VALUE = call()",
                vec![syntax_node("call", "call()", Vec::new(), &[])],
                &[("target", json!("VALUE"))],
            ),
        ],
        &[],
    );

    let rows = build_syntax_tree_graph_rows(meta("python", "pkg/stable.py"), &root).unwrap();
    let ids = rows
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect::<Vec<_>>();

    assert!(ids.contains(&"Module:e1d78e658a62137527fd"));
    assert!(ids.contains(&"ImportDeclaration:0b00e4257b4bd2af9e92"));
    assert!(ids.contains(&"Constant:f30f45c3854762d38187"));
}

#[test]
fn syntax_materializer_materializes_ordered_grammar_tree_with_provenance() {
    let mut function = syntax_node(
        "function_definition",
        "def handle():\n    pass",
        Vec::new(),
        &[("name", json!("handle"))],
    );
    function.field_name = Some("body".to_string());
    let mut class = syntax_node(
        "class_definition",
        "class Service:\n    def handle():\n        pass",
        vec![function],
        &[("name", json!("Service"))],
    );
    class.field_name = Some("body".to_string());
    let root = syntax_node(
        "module",
        "class Service:\n    def handle():\n        pass",
        vec![class],
        &[],
    );

    let rows = build_syntax_tree_graph_rows(meta("python", "pkg/service.py"), &root).unwrap();
    let syntax_nodes = rows
        .nodes
        .iter()
        .filter(|node| node.table == "SyntaxCapture")
        .collect::<Vec<_>>();
    assert_eq!(syntax_nodes.len(), 3);
    assert!(syntax_nodes
        .iter()
        .all(|node| { node.grammar_version.as_deref() == Some("tree_sitter_python@test") }));

    let root_syntax = syntax_nodes
        .iter()
        .find(|node| node.tree_sitter_node_type == "module")
        .unwrap();
    let class_syntax = syntax_nodes
        .iter()
        .find(|node| node.tree_sitter_node_type == "class_definition")
        .unwrap();
    let function_syntax = syntax_nodes
        .iter()
        .find(|node| node.tree_sitter_node_type == "function_definition")
        .unwrap();

    assert!(rows.edges.iter().any(|edge| {
        edge.edge_type == "EvidencedBy"
            && edge.kind == "syntax_root"
            && edge.target_id == root_syntax.id
    }));
    assert!(rows.edges.iter().any(|edge| {
        edge.edge_type == "SyntaxChild"
            && edge.source_id == root_syntax.id
            && edge.target_id == class_syntax.id
            && edge.field_name.as_deref() == Some("body")
            && edge.child_index == Some(0)
    }));
    assert!(rows.edges.iter().any(|edge| {
        edge.edge_type == "SyntaxChild"
            && edge.source_id == class_syntax.id
            && edge.target_id == function_syntax.id
            && edge.field_name.as_deref() == Some("body")
            && edge.child_index == Some(0)
    }));
    assert!(rows.edges.iter().any(|edge| {
        edge.edge_type == "DerivedFrom"
            && (edge.source_id.starts_with("Function:") || edge.source_id.starts_with("Method:"))
            && edge.target_id == function_syntax.id
    }));
}

fn meta(language: &str, path: &str) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("path".to_string(), path.to_string()),
        ("language".to_string(), language.to_string()),
        (
            "grammar_version".to_string(),
            format!("tree_sitter_{language}@test"),
        ),
        ("source_root".to_string(), "/repo".to_string()),
        ("repository_label".to_string(), "repo".to_string()),
    ])
}

fn syntax_node(
    node_type: &str,
    text: &str,
    children: Vec<SyntaxNode>,
    fields: &[(&str, Value)],
) -> SyntaxNode {
    SyntaxNode {
        node_type: node_type.to_string(),
        text: text.to_string(),
        span: crate::normalize::SourceSpan {
            line_start: Some(1),
            line_end: Some(text.lines().count().max(1) as i64),
            byte_start: Some(0),
            byte_end: Some(text.len() as i64),
        },
        capture_name: String::new(),
        field_name: None,
        children,
        fields: fields
            .iter()
            .map(|(key, value)| ((*key).to_string(), value.clone()))
            .collect(),
    }
}

#[test]
fn unresolved_symbol_preserves_source_language() {
    let mut builder = NativeBuilder::new(BTreeMap::from([
        ("path".to_string(), "src/lib.rs".to_string()),
        ("language".to_string(), "rust".to_string()),
    ]))
    .unwrap();
    let symbol = builder.symbol_node("missing");
    assert_eq!(symbol.metadata["resolution"], "name_placeholder");
    assert_eq!(symbol.language, "rust");
}
