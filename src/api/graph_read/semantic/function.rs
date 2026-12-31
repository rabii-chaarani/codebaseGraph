use super::*;

impl File<'_> {
    // Select a function by its name or by the declaration node itself.
    pub(super) fn function(&self, i: usize) -> Option<usize> {
        let node = self.nodes.get(i)?;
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
    pub(super) fn function_name(&self, i: usize) -> Option<usize> {
        let f = self.function(i)?;
        if self.c_family() {
            return self.c_name(f);
        }
        (f + 1..self.nodes[f].subtree_end)
            .find(|&n| self.nodes[n].parent == Some(f) && self.nodes[n].field == Some("name"))
    }
    pub(super) fn site(&self, i: usize) -> SyntaxNodeId {
        SyntaxNodeId {
            path: self.path.clone(),
            tree_key: self.key.into(),
            ordinal: i,
        }
    }
}
