mod dispatch;
mod emit;
mod file;
mod module;
mod scope;
mod syntax;
mod visit;
use super::{NativeBuilder, Owner};

use crate::syntax_materializer::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn build_tree(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        root_id: usize,
    ) -> Result<(), String> {
        let Some(root) = nodes.get_node(root_id) else {
            return Err("tree graph root node is missing".to_string());
        };
        let file = self.file_root()?;
        self.materialize_syntax_tree(nodes, root_id, &file.id)?;

        if matches!(
            root.node_type(),
            "Module" | "module" | "program" | "source_file"
        ) {
            let owner = self.module_owner(root, &file)?;
            for child_id in root.children {
                self.traverse_tree_node(nodes, *child_id, &owner)?;
            }
        } else {
            let owner = self.file_owner(&file)?;
            self.traverse_tree_node(nodes, root_id, &owner)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests;
