use super::*;
impl File<'_> {
    pub(super) fn attribute_names(&self, i: usize) -> Option<(String, String)> {
        let attr = self
            .ancestors(i)
            .find(|&p| self.nodes[p].kind == "attribute")?;
        let name = self
            .literal(self.children(attr).next()?)?
            .to_ascii_lowercase();
        let tag = self
            .literal(self.children(self.nodes[attr].parent?).next()?)?
            .to_ascii_lowercase();
        Some((tag, name))
    }
}
