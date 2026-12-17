use super::*;
pub(in crate::syntax_materializer) fn fortran_literal_capture(
    nodes: &NativeSyntaxArena<'_>,
    node: TreeNodeRef<'_>,
) -> Option<Capture> {
    if node.node_type() != "intrinsic_type" {
        return None;
    }
    let parent = node
        .parent_id
        .and_then(|parent_id| nodes.get_node(parent_id))?;
    if parent.node_type() != "variable_declaration" {
        return None;
    }
    Some(Capture {
        capture_name: String::new(),
        node_type: "integer".to_string(),
        label: parent.text().to_string(),
        text: parent.text().to_string(),
        line_start: node.line_start(),
        line_end: node.line_end(),
        byte_start: node.byte_start(),
        byte_end: node.byte_end(),
        fields: Vec::new(),
    })
}
