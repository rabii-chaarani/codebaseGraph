use super::*;
impl File<'_> {
    pub(super) fn external_mod(&self, module: &str) -> bool {
        let mut items = self.nodes.iter().enumerate().filter(|(i, n)| {
            n.kind == "mod_item"
                && n.parent == Some(0)
                && self.nodes.get(i + 1).and_then(binding::name) == Some(module)
        });
        matches!(items.next(),Some((i,n)) if n.subtree_end==i+2) && items.next().is_none()
    }
}
