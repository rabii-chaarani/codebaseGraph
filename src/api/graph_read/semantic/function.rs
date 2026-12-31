use super::*;

impl File<'_> {
    // Select a function by its name or by the declaration node itself.
    pub(super) fn function(&self, i: usize) -> Option<usize> {
        let node = self.nodes.get(i)?;
        match (node.kind, node.field, self.parent_kind(i)) {
            ("function_definition" | "function_declaration", _, _) => Some(i),
            ("identifier", Some("name"), "function_definition" | "function_declaration") => {
                node.parent
            }
            _ => None,
        }
    }
    pub(super) fn function_name(&self, i: usize) -> Option<usize> {
        let f = self.function(i)?;
        (self.nodes.get(f + 1)?.field == Some("name")).then_some(f + 1)
    }
    pub(super) fn site(&self, i: usize) -> SyntaxNodeId {
        SyntaxNodeId {
            path: self.path.clone(),
            tree_key: self.key.into(),
            ordinal: i,
        }
    }
}
