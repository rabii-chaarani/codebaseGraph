use super::*;

impl File<'_> {
    pub(super) fn ancestors(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.nodes[i].parent, |&p| self.nodes[p].parent)
    }

    pub(super) fn scopes(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let skip = usize::from(
            self.nodes[i].field == Some("name") && self.parent_kind(i) == "function_definition",
        );
        self.ancestors(i)
            .filter(|&p| matches!(self.nodes[p].kind, "function_definition" | "module"))
            .skip(skip)
    }

    pub(super) fn parent_kind(&self, i: usize) -> &'static str {
        self.nodes[i].parent.map_or("", |p| self.nodes[p].kind)
    }

    // A nested function introduces its name here, and owns its own body.
    pub(super) fn local_nodes(&self, scope: usize) -> impl Iterator<Item = usize> + '_ {
        let mut i = scope + 1;
        std::iter::from_fn(move || {
            if i >= self.nodes[scope].subtree_end {
                return None;
            }
            let current = i;
            let node = &self.nodes[i];
            i = if node.kind == "function_definition" {
                node.subtree_end
            } else {
                i + 1
            };
            Some(current)
        })
    }
}
