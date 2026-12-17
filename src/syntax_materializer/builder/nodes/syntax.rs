use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn syntax_capture(&mut self, capture: &Capture) -> String {
        let stable_key = [
            self.path.as_str(),
            capture.node_type.as_str(),
            &stable_optional_i64(capture.line_start),
            &stable_optional_i64(capture.byte_start),
            capture.label.as_str(),
        ]
        .join("|");
        let syntax_id = graph_id("SyntaxCapture", &stable_key);
        if self.nodes.contains_key(&syntax_id) {
            return syntax_id;
        }

        let node = self.syntax_row(capture, &syntax_id, fields(stable_key, capture));
        self.add_node(node);
        syntax_id
    }
    fn syntax_row(
        &self,
        capture: &Capture,
        syntax_id: &str,
        metadata: Map<String, Value>,
    ) -> GraphNodeRow {
        let summary = capture.text.chars().take(160).collect();
        GraphNodeRow {
            id: syntax_id.to_owned(),
            table: "SyntaxCapture".to_string(),
            label: syntax_label(capture),
            kind: capture.node_type.clone(),
            language: self.language.clone(),
            grammar_version: self.grammar_version.clone(),
            path: self.path.clone(),
            qualified_name: String::new(),
            scope_id: String::new(),
            line_start: capture.line_start,
            line_end: capture.line_end,
            byte_start: capture.byte_start,
            byte_end: capture.byte_end,
            tree_sitter_node_type: capture.node_type.clone(),
            capture_name: capture.capture_name.clone(),
            summary,
            metadata: Value::Object(metadata),
        }
    }
}
pub(super) fn fields(stable_key: String, capture: &Capture) -> Map<String, Value> {
    let mut metadata = empty_metadata();
    metadata.insert("canonical_key".to_string(), Value::String(stable_key));
    metadata.insert(
        "fields".to_string(),
        Value::Array(
            capture
                .fields
                .iter()
                .map(|field| Value::String(field.clone()))
                .collect(),
        ),
    );
    metadata
}
fn syntax_label(capture: &Capture) -> String {
    if capture.capture_name.is_empty() {
        capture.node_type.clone()
    } else {
        capture.capture_name.clone()
    }
}
