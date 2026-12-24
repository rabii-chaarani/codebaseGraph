use super::named::NamedTree;
use tree_sitter::TreeCursor;

/// Tracks all native children even when the current node is anonymous.
struct Frame {
    /// None for anonymous nodes except a possible anonymous root.
    retained: Option<usize>,
    /// Index of the next native child, counting punctuation.
    next_child: usize,
}

#[derive(Default)]
struct Walk {
    tree: NamedTree,
    // Each native ancestor has a frame. Only retained ancestors count siblings.
    path: Vec<Frame>,
    // (preorder index, next retained child ordinal) for each named ancestor.
    owners: Vec<(usize, usize)>,
}

/// Walk each cursor edge once. After the last child, unwind until a sibling
/// exists or the root closes. The stacks grow with depth, independent of width.
pub(super) fn collect(mut cursor: TreeCursor, source: &str) -> NamedTree {
    let mut walk = Walk::default();
    loop {
        walk.enter(&cursor, source);
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            walk.leave();
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return walk.tree;
            }
        }
    }
}

impl Walk {
    // At exit the next free ordinal is the exclusive subtree boundary.
    fn leave(&mut self) {
        // Every successful cursor descent (and the initial root visit)
        // pushes one frame. Anonymous frames leave the owner stack alone.
        if let Some(index) = self.path.pop().unwrap().retained {
            self.tree.nodes[index].subtree_end = self.tree.nodes.len();
            self.owners.pop();
        }
    }

    // Advance the native counter before filtering. For example, a comma
    // changes the next argument's native index but leaves its retained
    // sibling position unchanged. At the root both counters start at zero.
    fn enter(&mut self, cursor: &TreeCursor, source: &str) {
        let child_index = self.path.last_mut().map_or(0, |frame| {
            frame.next_child += 1;
            frame.next_child - 1
        });
        let retained = self
            .tree
            .append(cursor, source, child_index, self.owners.last_mut());
        if let Some(index) = retained {
            self.owners.push((index, 0));
        }
        self.path.push(Frame {
            retained,
            next_child: 0,
        });
    }
}
