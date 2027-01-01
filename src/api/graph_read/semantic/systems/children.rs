use super::*;
impl File<'_> {
    // Direct children are contiguous subtrees. Jump past descendants so
    // a nested declarator cannot masquerade as the enclosing name.
    pub(in super::super) fn children(&self, p: usize) -> impl Iterator<Item = usize> + '_ {
        let mut next = p + 1;
        std::iter::from_fn(move || {
            if next >= self.nodes[p].subtree_end {
                return None;
            }
            let i = next;
            next = self.nodes[i].subtree_end;
            Some(i)
        })
    }
    pub(in super::super) fn field_child(&self, p: usize, field: &str) -> Option<usize> {
        let mut fields = self
            .children(p)
            .filter(|&i| self.nodes[i].field == Some(field));
        let only = fields.next()?;
        fields.next().is_none().then_some(only)
    }
}
