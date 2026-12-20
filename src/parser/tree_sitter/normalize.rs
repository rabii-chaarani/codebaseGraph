use crate::normalize::SyntaxNode;
use crate::parser::fields::{
    first_field_label, named_children_with_indices, node_text, tree_sitter_fields,
};
use tree_sitter::Node;
pub(super) fn normalize_tree_sitter_node(node: Node<'_>, source_bytes: &[u8]) -> SyntaxNode {
    let fields = tree_sitter_fields(node, source_bytes);
    let children = named_children_with_indices(node)
        .into_iter()
        .map(|(index, child)| {
            let mut normalized = normalize_tree_sitter_node(child, source_bytes);
            normalized.field_name = u32::try_from(index)
                .ok()
                .and_then(|index| node.field_name_for_child(index))
                .map(str::to_string);
            normalized
        })
        .collect();
    let text = node_text(node, source_bytes)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| first_field_label(&fields));
    SyntaxNode {
        node_type: node.kind().to_string(),
        text,
        span: span(node),
        capture_name: String::new(),
        field_name: None,
        children,
        fields,
    }
}

fn span(node: Node<'_>) -> crate::normalize::SourceSpan {
    crate::normalize::SourceSpan {
        line_start: Some((node.start_position().row + 1) as i64),
        line_end: Some((node.end_position().row + 1) as i64),
        byte_start: Some(node.start_byte() as i64),
        byte_end: Some(node.end_byte() as i64),
    }
}
