use super::named::{MissingToken, NamedNode, NamedTree};
use tree_sitter::TreeCursor;

impl NamedTree {
    // The root has no owner and must survive even in error recovery. An
    // anonymous child never consumes a retained sibling position, but its
    // descendants can still attach to the current owner.
    pub(super) fn append(
        &mut self,
        cursor: &TreeCursor,
        source: &str,
        child_index: usize,
        owner: Option<&mut (usize, usize)>,
    ) -> Option<usize> {
        let node = cursor.node();
        if !node.is_named() && owner.is_some() {
            if let Some((parent, _)) = owner.filter(|_| node.is_missing()) {
                self.missing_tokens.push(MissingToken {
                    parent: *parent,
                    kind: node.kind(),
                    byte: node.start_byte(),
                    child_index,
                    field: cursor.field_name(),
                });
            }
            return None;
        }
        let mut value = named(cursor, source, child_index);
        if let Some((parent, sibling)) = owner {
            value.parent = Some(*parent);
            value.sibling = *sibling;
            *sibling += 1;
        }
        self.nodes.push(value);
        Some(self.nodes.len() - 1)
    }
}

fn named(cursor: &TreeCursor, source: &str, child_index: usize) -> NamedNode {
    let node = cursor.node();
    let bytes = node.byte_range();
    // Native leaf spans are disjoint. Copying internal spans here would
    // repeat the same text once per nesting level on deeply nested input.
    let preview = (node.child_count() == 0 && !bytes.is_empty())
        .then(|| source[bytes.clone()].chars().take(160).collect());
    NamedNode {
        kind: node.kind(),
        parent: None,
        subtree_end: 0,
        child_index,
        sibling: 0,
        field: cursor.field_name(),
        bytes,
        preview,
        lines: node.start_position().row + 1..=node.end_position().row + 1,
        missing: node.is_missing(),
        error: node.is_error(),
        has_error: node.has_error(),
    }
}
