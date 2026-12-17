use super::json_value_label;
use crate::normalize::SyntaxNode;
use serde_json::Value;

pub(super) struct NativeSyntaxArena<'a> {
    pub(super) nodes: Vec<NativeSyntaxNode<'a>>,
    pub(super) root_id: usize,
}

pub(super) struct NativeSyntaxNode<'a> {
    pub(super) parent_id: Option<usize>,
    pub(super) node: &'a SyntaxNode,
    pub(super) children: Vec<usize>,
}

#[derive(Clone, Copy)]
pub(super) struct TreeNodeRef<'a> {
    pub(super) parent_id: Option<usize>,
    pub(super) children: &'a [usize],
    pub(super) node: &'a SyntaxNode,
}

mod capture;
mod location;
mod tree;
#[cfg(test)]
#[test]
fn node_view_preserves_parent_and_children() {
    let node = SyntaxNode {
        node_type: "root".into(),
        text: String::new(),
        capture_name: String::new(),
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        field_name: None,
        children: vec![],
        fields: Default::default(),
    };
    let entry = NativeSyntaxNode {
        node: &node,
        parent_id: Some(1),
        children: vec![3],
    };
    let view = reference::view(&entry);
    assert_eq!(view.children, &[3]);
    assert_eq!(view.parent_id, Some(1));
}

mod reference;
