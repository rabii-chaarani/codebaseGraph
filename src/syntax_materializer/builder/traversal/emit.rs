use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_tree_node(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        node: TreeNodeRef<'_>,
        owner: &Owner,
    ) -> Result<Option<Owner>, String> {
        let mut capture = tree_capture(node);
        if self.language == "python" {
            capture.capture_name.clear();
        }
        let syntax_id = self.syntax_capture(&capture);
        let capture_table = table_for_capture(&capture.capture_name, owner);
        let from_capture = capture_table.is_some();
        let Some(table) = capture_table.or_else(|| table_for_node_type(&capture.node_type, owner))
        else {
            return Ok(None);
        };

        let semantic = self.dispatch(nodes, node, owner, &table, &capture, &syntax_id)?;
        if !scope::needed(&table) {
            return Ok(None);
        }
        let scope = self.link_scope(&semantic, &table)?;
        if scope::signature(&table, &self.language, from_capture) {
            self.emit_tree_parameters(nodes, node, &semantic)?;
            self.emit_tree_return_type(nodes, node, &semantic)?;
        }
        Ok(Some(next_owner(&semantic, table, &scope)))
    }
}
fn next_owner(semantic: &GraphNodeRow, table: String, scope: &GraphNodeRow) -> Owner {
    Owner {
        node_id: semantic.id.clone(),
        table,
        qualified_name: semantic.qualified_name.clone(),
        scope_id: scope.id.clone(),
    }
}
