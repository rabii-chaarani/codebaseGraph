use super::*;
impl NativeBuilder {
    pub(super) fn module_owner(
        &mut self,
        root: TreeNodeRef<'_>,
        file: &GraphNodeRow,
    ) -> Result<Owner, String> {
        let root_capture = tree_capture(root);
        let syntax_id = self.syntax_capture(&root_capture);
        let module = self.semantic_node(
            "Module",
            &root_capture,
            &module_label(&self.path),
            &file.id,
            "",
            None,
        );
        let module_scope = self.scope_for(&module);
        self.link_module(file, &module, &module_scope)?;
        if should_derive_root_module(&self.language, root.node_type()) {
            self.derived_from(&module.id, &syntax_id)?;
        }
        let owner = Owner {
            node_id: module.id.clone(),
            table: "Module".to_string(),
            qualified_name: module.qualified_name.clone(),
            scope_id: module_scope.id.clone(),
        };
        Ok(owner)
    }
    fn link_module(
        &mut self,
        file: &GraphNodeRow,
        module: &GraphNodeRow,
        module_scope: &GraphNodeRow,
    ) -> Result<(), String> {
        self.edge(
            "Contains",
            &file.id,
            &module.id,
            "file_module",
            empty_metadata(),
        )?;
        self.edge(
            "Contains",
            &module.id,
            &module_scope.id,
            "module_contains_scope",
            empty_metadata(),
        )?;
        self.edge(
            "HasScope",
            &module.id,
            &module_scope.id,
            "module_scope",
            empty_metadata(),
        )?;
        Ok(())
    }
}
