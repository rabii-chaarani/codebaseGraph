use super::*;
pub(super) fn view<'a>(node: &'a NativeSyntaxNode<'_>) -> TreeNodeRef<'a> {
    TreeNodeRef {
        parent_id: node.parent_id,
        children: &node.children,
        node: node.node,
    }
}
