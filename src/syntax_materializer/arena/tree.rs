use super::*;
impl<'a> NativeSyntaxArena<'a> {
    pub(in crate::syntax_materializer) fn new(root: &'a SyntaxNode) -> Self {
        let mut arena = Self {
            nodes: Vec::new(),
            root_id: 0,
        };
        arena.root_id = arena.append(root, None);
        arena
    }

    pub(in crate::syntax_materializer) fn append(
        &mut self,
        node: &'a SyntaxNode,
        parent_id: Option<usize>,
    ) -> usize {
        let node_id = self.nodes.len();
        self.nodes.push(NativeSyntaxNode {
            parent_id,
            node,
            children: Vec::new(),
        });
        let children = node
            .children
            .iter()
            .map(|child| self.append(child, Some(node_id)))
            .collect();
        self.nodes[node_id].children = children;
        node_id
    }

    pub(in crate::syntax_materializer) fn get_node(&self, id: usize) -> Option<TreeNodeRef<'_>> {
        self.nodes.get(id).map(reference::view)
    }
}
