use super::*;
impl NativeBuilder {
    pub(super) fn file_root(&mut self) -> Result<GraphNodeRow, String> {
        let repository_label = self.repository_label.clone();
        let source_root = self.source_root.clone();
        let path = self.path.clone();
        let repository = self.support_node("Repository", &repository_label, &repository_label, "");
        let source = self.support_node("SourceRoot", &source_root, &source_root, &source_root);

        let file_label = label(&self.path).to_owned();
        let file = self.support_node("File", &path, &file_label, &path);
        self.edge(
            "Contains",
            &repository.id,
            &source.id,
            "repository_source_root",
            empty_metadata(),
        )?;
        self.edge(
            "Contains",
            &source.id,
            &file.id,
            "source_root_file",
            empty_metadata(),
        )?;
        Ok(file)
    }
    pub(super) fn file_owner(&mut self, file: &GraphNodeRow) -> Result<Owner, String> {
        let file_scope = self.scope_for(file);
        self.edge(
            "HasScope",
            &file.id,
            &file_scope.id,
            "file_scope",
            empty_metadata(),
        )?;
        let owner = Owner {
            node_id: file.id.clone(),
            table: "File".to_string(),
            qualified_name: file.qualified_name.clone(),
            scope_id: file_scope.id.clone(),
        };
        Ok(owner)
    }
}
pub(super) fn label(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
