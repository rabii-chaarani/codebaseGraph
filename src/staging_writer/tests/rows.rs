use super::*;

#[test]
fn writes_typed_rows_and_connectors_without_bulk_protocol() {
    let staging_dir = temp_staging_dir("typed_rows_and_connectors");
    let partition = partition(
        "hash-1",
        vec![
            node("file:one", "File", "file.py"),
            node("sym:one", "Symbol", "foo"),
        ],
        vec![edge("edge:one", "Contains", "file:one", "sym:one")],
    );

    let mut staging = StagingAccumulator::new(&staging_dir.to_string_lossy());
    staging.add_partition(&partition);
    let result = staging.finish().unwrap();

    assert_eq!(result.node_rows, 2);
    assert_eq!(result.edge_rows, 1);
    assert_eq!(result.connector_rows, 2);
    assert_eq!(result.copy_calls, 5);
    assert!(result
        .copy_statements
        .iter()
        .any(|statement| statement.starts_with("COPY `File` FROM ")));
    assert!(staging_dir.join("file.json").exists());
    assert!(staging_dir.join("symbol.json").exists());
    assert!(staging_dir.join("contains.json").exists());
    assert!(staging_dir
        .join("from_contains__file__contains.csv")
        .exists());
    assert!(staging_dir
        .join("to_contains__contains__symbol.csv")
        .exists());

    let file_rows = read_json_array(&staging_dir.join("file.json"));
    assert_eq!(file_rows[0]["content_hash"], "hash-1");
}

#[test]
fn writes_grammar_provenance_and_ordered_syntax_child_rows() {
    let staging_dir = temp_staging_dir("syntax_structure");
    let mut root = node("syntax:root", "SyntaxCapture", "module");
    root.grammar_version = Some("tree_sitter_rust@0.24.2".to_string());
    let mut child = node("syntax:child", "SyntaxCapture", "function_item");
    child.grammar_version = Some("tree_sitter_rust@0.24.2".to_string());
    let mut syntax_child = edge(
        "edge:syntax-child",
        "SyntaxChild",
        "syntax:root",
        "syntax:child",
    );
    syntax_child.kind = "syntax_child".to_string();
    syntax_child.field_name = Some("body".to_string());
    syntax_child.child_index = Some(0);

    let mut staging = StagingAccumulator::new(&staging_dir.to_string_lossy());
    staging.add_partition(&partition("hash-1", vec![root, child], vec![syntax_child]));
    let result = staging.finish().unwrap();

    assert_eq!(result.edge_rows, 1);
    assert_eq!(result.connector_rows, 2);
    let syntax_rows = read_json_array(&staging_dir.join("syntaxcapture.json"));
    assert!(syntax_rows
        .iter()
        .all(|row| { row["grammar_version"] == "tree_sitter_rust@0.24.2" }));
    let edge_rows = read_json_array(&staging_dir.join("syntaxchild.json"));
    assert_eq!(edge_rows[0]["field_name"], "body");
    assert_eq!(edge_rows[0]["child_index"], 0);
    assert!(staging_dir
        .join("from_syntaxchild__syntaxcapture__syntaxchild.csv")
        .exists());
    assert!(staging_dir
        .join("to_syntaxchild__syntaxchild__syntaxcapture.csv")
        .exists());
}

#[test]
fn duplicate_typed_rows_keep_first_non_empty_fields() {
    let staging_dir = temp_staging_dir("duplicate_merge");
    let mut first = node("sym:one", "Symbol", "");
    first.label.clear();
    first.line_start = None;
    first.byte_start = Some(8);
    first.summary = "first-summary".to_string();
    let mut second = node("sym:one", "Symbol", "foo");
    second.label = "second-label".to_string();
    second.line_start = Some(42);
    second.byte_start = Some(12);
    second.summary = "second-summary".to_string();
    second.metadata = json!({"source": "later"});
    let first_file = node("file:one", "File", "file.py");
    let second_file = node("file:one", "File", "file.py");
    let first_partition = partition("", vec![first, first_file], Vec::new());
    let second_partition = partition("hash-2", vec![second, second_file], Vec::new());

    let mut staging = StagingAccumulator::new(&staging_dir.to_string_lossy());
    staging.add_partition(&first_partition);
    staging.add_partition(&second_partition);
    let result = staging.finish().unwrap();

    assert_eq!(result.node_rows, 2);
    let symbol_rows = read_json_array(&staging_dir.join("symbol.json"));
    assert_eq!(symbol_rows[0]["label"], "second-label");
    assert_eq!(symbol_rows[0]["summary"], "first-summary");
    assert_eq!(symbol_rows[0]["line_start"], 42);
    assert_eq!(symbol_rows[0]["byte_start"], 8);
    assert!(symbol_rows[0].get("span").is_none());
    assert_eq!(symbol_rows[0]["metadata"], json!({"source": "later"}));
    let file_rows = read_json_array(&staging_dir.join("file.json"));
    assert_eq!(file_rows[0]["content_hash"], "hash-2");
}

#[test]
fn connector_generation_requires_existing_endpoints() {
    let staging_dir = temp_staging_dir("missing_endpoint");
    let partition = partition(
        "hash-1",
        vec![node("file:one", "File", "file.py")],
        vec![edge("edge:one", "Contains", "file:one", "sym:missing")],
    );

    let mut staging = StagingAccumulator::new(&staging_dir.to_string_lossy());
    staging.add_partition(&partition);
    let error = staging.finish().unwrap_err();

    assert!(error
        .to_string()
        .contains("edge edge:one references missing target node sym:missing"));
}

#[test]
fn connector_generation_allows_target_in_later_partition() {
    let staging_dir = temp_staging_dir("deferred_connector");
    let first = partition(
        "hash-1",
        vec![node("file:one", "File", "file.py")],
        vec![edge("edge:one", "Contains", "file:one", "sym:later")],
    );
    let second = partition(
        "hash-2",
        vec![node("sym:later", "Symbol", "foo")],
        Vec::new(),
    );

    let mut staging = StagingAccumulator::new(&staging_dir.to_string_lossy());
    staging.add_partition(&first);
    staging.add_partition(&second);
    let result = staging.finish().unwrap();

    assert_eq!(result.connector_rows, 2);
    assert!(staging_dir
        .join("from_contains__file__contains.csv")
        .exists());
    assert!(staging_dir
        .join("to_contains__contains__symbol.csv")
        .exists());
}
