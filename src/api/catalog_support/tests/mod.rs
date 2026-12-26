use super::schema_statements_from_copy_statements;

#[test]
fn declared_schema_includes_ordered_syntax_relationship_columns() {
    let statements = schema_statements_from_copy_statements(
        false,
        &["COPY `SyntaxCapture` FROM \"/tmp/syntaxcapture.json\";".to_string()],
    );

    assert!(statements.iter().any(|statement| {
        statement.contains("CREATE NODE TABLE IF NOT EXISTS `SyntaxCapture`")
            && statement.contains("`grammar_version` STRING")
    }));
    assert!(statements.iter().any(|statement| {
        statement.contains("CREATE NODE TABLE IF NOT EXISTS `SyntaxChild`")
            && statement.contains("`field_name` STRING")
            && statement.contains("`child_index` INT64")
    }));
    assert!(statements.iter().any(|statement| {
        statement.contains("CREATE REL TABLE IF NOT EXISTS `FROM_SyntaxChild`")
            && statement.contains("FROM `SyntaxCapture` TO `SyntaxChild`")
    }));
    let fts = schema_statements_from_copy_statements(
        true,
        &["COPY `SyntaxCapture` FROM \"/tmp/syntaxcapture.json\";".to_string()],
    );
    assert!(fts.iter().any(|statement| {
        statement.contains("CREATE_FTS_INDEX('SyntaxCapture', 'idx_syntax_captures_SyntaxCapture'")
            && statement.contains("'tree_sitter_node_type'")
            && statement.contains("'text'")
    }));
}

use super::{columns, declared, BTreeSet};

#[test]
fn incomplete_relations_do_not_add_tables() {
    let mut nodes = BTreeSet::new();
    let item = serde_json::json!({"name":"Edge","source_types":["File"]});
    assert!(declared::decode(&item, &mut nodes).is_none());
    assert!(nodes.is_empty());
}

#[test]
fn only_file_tables_include_content_hash() {
    let field = ("content_hash", "STRING");
    assert!(columns::node_fields("File").contains(&field));
    assert!(!columns::node_fields("Function").contains(&field));
}
