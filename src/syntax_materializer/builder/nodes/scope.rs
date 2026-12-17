use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn scope_for(
        &mut self,
        owner: &GraphNodeRow,
    ) -> GraphNodeRow {
        let stable_key = format!("{}|{}|scope", self.path, owner.id);
        let metadata = properties::canonical(&stable_key);
        let node = GraphNodeRow {
            id: graph_id("Scope", &stable_key),
            table: "Scope".to_string(),
            label: format!("{} scope", owner.label),
            kind: format!("{}_scope", owner.table.to_lowercase()),
            language: owner.language.clone(),
            grammar_version: None,
            path: owner.path.clone(),
            qualified_name: name(owner),
            scope_id: owner.id.clone(),
            line_start: owner.line_start,
            line_end: owner.line_end,
            byte_start: owner.byte_start,
            byte_end: owner.byte_end,
            summary: format!("Scope for {}", owner.label),
            metadata: Value::Object(metadata),
            ..Default::default()
        };
        self.add_node(node)
    }
}
pub(super) fn name(owner: &GraphNodeRow) -> String {
    format!(
        "{}.<scope>",
        if owner.qualified_name.is_empty() {
            &owner.label
        } else {
            &owner.qualified_name
        }
    )
}
