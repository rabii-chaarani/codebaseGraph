use super::*;
impl NativeBuilder {
    pub(super) fn dependency(
        &mut self,
        imported: &str,
        semantic_id: &str,
        syntax_id: &str,
    ) -> Result<(), String> {
        if !imported.is_empty() {
            let path = self.path.clone();
            let dependency = self.support_node("Dependency", imported, imported, &path);
            self.edge(
                "DependsOn",
                semantic_id,
                &dependency.id,
                "import_dependency",
                empty_metadata(),
            )?;
            self.edge(
                "EvidencedBy",
                &dependency.id,
                syntax_id,
                "parser_evidence",
                empty_metadata(),
            )?;
        }
        Ok(())
    }
}
