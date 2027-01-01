use super::*;

impl File<'_> {
    // Traverse only the selected body. Only Python evaluates a nested header
    // here but its body belongs to a different invocation.
    pub(super) fn body_calls(&self, f: usize) -> impl Iterator<Item = usize> + '_ {
        let end = self.nodes[f].subtree_end;
        let mut cursor = if self.procedural() {
            f + 1
        } else {
            (f + 1..end).find(|&i| self.is_body(i)).unwrap_or(end)
        };
        let start = cursor;
        std::iter::from_fn(move || {
            if cursor >= end {
                return None;
            }
            let i = cursor;
            cursor = if self.nodes[i].kind == "function_declaration"
                || (i != start && self.is_body(i))
            {
                self.nodes[i].subtree_end
            } else {
                i + 1
            };
            Some(i)
        })
    }
    pub(super) fn is_body(&self, i: usize) -> bool {
        self.nodes[i].field == Some("body")
            && self.nodes[i]
                .parent
                .is_some_and(|f| self.function(f) == Some(f))
    }
}
