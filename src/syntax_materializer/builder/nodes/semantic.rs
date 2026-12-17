use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn semantic_node(
        &mut self,
        table: &str,
        capture: &Capture,
        label: &str,
        owner_id: &str,
        owner_qualified_name: &str,
        metadata: Option<Map<String, Value>>,
    ) -> GraphNodeRow {
        let qualified_name = qualified_name(owner_qualified_name, label);
        let stable_key = key(&self.path, table, &qualified_name, capture, label);
        let mut data = properties::canonical(&stable_key);
        if let Some(extra) = metadata {
            data.extend(extra);
        }
        let row = self.semantic_row(
            table,
            capture,
            label,
            owner_id,
            qualified_name,
            (stable_key, data),
        );
        self.add_node(row)
    }
    fn semantic_row(
        &self,
        table: &str,
        capture: &Capture,
        label: &str,
        owner_id: &str,
        qualified_name: String,
        (stable_key, node_metadata): (String, Map<String, Value>),
    ) -> GraphNodeRow {
        GraphNodeRow {
            id: graph_id(table, &stable_key),
            table: table.to_string(),
            label: label.to_string(),
            kind: kind_for(table, &capture.node_type),
            language: self.language.clone(),
            grammar_version: None,
            path: self.path.clone(),
            qualified_name,
            scope_id: owner_id.to_string(),
            line_start: capture.line_start,
            line_end: capture.line_end,
            byte_start: capture.byte_start,
            byte_end: capture.byte_end,
            tree_sitter_node_type: capture.node_type.clone(),
            capture_name: capture.capture_name.clone(),
            summary: properties::summary(table, capture, label),
            metadata: Value::Object(node_metadata),
        }
    }
}
fn key(path: &str, table: &str, qualified_name: &str, capture: &Capture, label: &str) -> String {
    [
        path,
        table,
        qualified_name,
        capture.node_type.as_str(),
        &stable_optional_i64(capture.line_start),
        &stable_optional_i64(capture.byte_start),
        label,
    ]
    .join("|")
}
