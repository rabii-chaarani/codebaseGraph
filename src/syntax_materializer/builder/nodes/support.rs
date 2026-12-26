use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn support_node(
        &mut self,
        table: &str,
        stable_key: &str,
        label: &str,
        path: &str,
    ) -> GraphNodeRow {
        let metadata = properties::canonical(stable_key);
        let node = GraphNodeRow {
            id: graph_id(table, stable_key),
            table: table.to_string(),
            label: label.to_string(),
            kind: table.to_lowercase(),
            path: path.to_string(),
            summary: label.to_string(),
            metadata: Value::Object(metadata),
            ..Default::default()
        };
        self.add_node(node)
    }
    pub(in crate::syntax_materializer) fn symbol_node(&mut self, label: &str) -> GraphNodeRow {
        let stable_key = format!("{}|Symbol|{}", self.path, label.trim());

        let mut metadata = properties::canonical(&stable_key);
        metadata.insert(
            "resolution".to_string(),
            Value::String("name_placeholder".to_string()),
        );
        let node = GraphNodeRow {
            id: graph_id("Symbol", &stable_key),
            table: "Symbol".to_string(),
            label: label.trim().to_string(),
            kind: "symbol_reference".to_string(),
            language: self.language.clone(),
            path: self.path.clone(),
            qualified_name: label.trim().to_string(),
            summary: label.trim().to_string(),
            metadata: Value::Object(metadata),
            ..Default::default()
        };
        self.add_node(node)
    }
}
