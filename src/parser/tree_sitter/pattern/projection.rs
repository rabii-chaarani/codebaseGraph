use super::*;
use std::collections::HashMap;
use tree_sitter::{Node, Tree};

#[derive(Clone, Copy)]
pub(super) struct Location {
    pub ordinal: Option<usize>,
    pub field: Option<&'static str>,
}
/// Track only captured native nodes. A single preorder walk supplies fields
/// even for anonymous captures and disambiguates coincident missing spans.
pub(super) struct Projection(HashMap<usize, Option<Location>>);
impl Projection {
    pub fn build<'a>(
        tree: &Tree,
        nodes: impl Iterator<Item = Node<'a>>,
        control: &Control<'_>,
    ) -> Result<Self> {
        let mut targets: HashMap<_, _> = nodes.map(|n| (n.id(), None)).collect();
        let mut remaining = targets.len();
        let mut cursor = tree.walk();
        let mut ordinal = 0;
        while remaining > 0 {
            control.check()?;
            let node = cursor.node();
            if let Some(slot) = targets.get_mut(&node.id()) {
                *slot = Some(Location {
                    ordinal: node.is_named().then_some(ordinal),
                    field: cursor.field_name(),
                });
                remaining -= 1;
            }
            ordinal += usize::from(node.is_named() || ordinal == 0);
            if !advance(&mut cursor) {
                break;
            }
        }
        Ok(Self(targets))
    }
    pub fn get(&self, node: Node<'_>) -> Result<Location> {
        self.0
            .get(&node.id())
            .copied()
            .flatten()
            .ok_or_else(|| invalid("missing native capture"))
    }
}
fn advance(cursor: &mut tree_sitter::TreeCursor<'_>) -> bool {
    if cursor.goto_first_child() {
        return true;
    }
    while !cursor.goto_next_sibling() {
        if !cursor.goto_parent() {
            return false;
        }
    }
    true
}
