use super::*;

impl File<'_> {
    // Select a function by its name or by the declaration node itself.
    pub(super) fn function(&self, i: usize) -> Option<usize> {
        let node = self.nodes.get(i)?;
        if self.procedural() {
            return self.procedure_id(i);
        }
        if self.c_family() {
            return self.c_function(i);
        }
        match (node.kind, node.field, self.parent_kind(i)) {
            ("function_definition" | "function_declaration" | "function_item", _, _) => Some(i),
            (
                "identifier",
                Some("name"),
                "function_definition" | "function_declaration" | "function_item",
            ) => node.parent,
            _ => None,
        }
    }
    pub(super) fn site(&self, i: usize) -> SyntaxNodeId {
        SyntaxNodeId {
            path: self.path.clone(),
            tree_key: self.key.into(),
            ordinal: i,
        }
    }
}
