use super::*;
pub(super) fn needed(table: &str) -> bool {
    matches!(table, "Class" | "Function" | "Method" | "Component")
}
impl NativeBuilder {
    pub(super) fn link_scope(
        &mut self,
        semantic: &GraphNodeRow,
        table: &str,
    ) -> Result<GraphNodeRow, String> {
        let scope = self.scope_for(semantic);
        self.edge(
            "Contains",
            &semantic.id,
            &scope.id,
            &format!("{}_contains_scope", table.to_lowercase()),
            empty_metadata(),
        )?;
        self.edge(
            "HasScope",
            &semantic.id,
            &scope.id,
            &format!("{}_scope", table.to_lowercase()),
            empty_metadata(),
        )?;
        Ok(scope)
    }
}
pub(super) fn signature(table: &str, language: &str, from_capture: bool) -> bool {
    matches!(table, "Function" | "Method") && (language == "python" || !from_capture)
}
