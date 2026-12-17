use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_tree_import(
        &mut self,
        node: TreeNodeRef<'_>,
        owner: &Owner,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        let mut capture = tree_capture(node);
        if self.language == "python" {
            capture.capture_name.clear();
        }
        if let Some(label) = import_label(node) {
            capture.label = label;
        }
        self.emit_import(&capture, owner, syntax_id)
    }

    pub(in crate::syntax_materializer) fn emit_import(
        &mut self,
        capture: &Capture,
        owner: &Owner,
        syntax_id: &str,
    ) -> Result<GraphNodeRow, String> {
        let imported = capture.label.clone();
        let mut metadata = empty_metadata();
        metadata.insert("imported_name".to_string(), Value::String(imported.clone()));
        let semantic = self.semantic_node(
            "ImportDeclaration",
            capture,
            &imported,
            &owner.node_id,
            "",
            Some(metadata),
        );
        self.connect_owner(owner, &semantic)?;

        self.edge_if_allowed(
            "Imports",
            source(owner),
            &semantic.id,
            "declares_import",
            empty_metadata(),
        )?;
        self.derived_from(&semantic.id, syntax_id)?;
        self.dependency(&imported, &semantic.id, syntax_id)?;
        Ok(semantic)
    }
}
pub(super) fn source(owner: &Owner) -> &str {
    if matches!(
        owner.table.as_str(),
        "Repository"
            | "SourceRoot"
            | "File"
            | "Module"
            | "Class"
            | "Function"
            | "Method"
            | "Component"
    ) {
        &owner.node_id
    } else {
        &owner.scope_id
    }
}
