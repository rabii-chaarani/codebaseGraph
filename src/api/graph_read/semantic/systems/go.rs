use super::*;
impl File<'_> {
    pub(super) fn go_local(&self, i: usize, text: &str, site: usize) -> Candidate {
        let name = if self.nodes[i].kind == "short_var_declaration" {
            let list = self.field_child(i, "left").ok_or(Unsupported)?;
            let mut ids = self.children(list);
            let first = ids.next().ok_or(Unsupported)?;
            if ids.next().is_some() {
                return Err(Unsupported);
            }
            first
        } else {
            self.field_child(i, "name").ok_or(Unsupported)?
        };
        // A short declaration's RHS observes the previous binding.
        if site != name && site < self.nodes[i].subtree_end {
            return Ok(None);
        }
        if self.nodes[name].preview.as_deref() == Some("_") {
            return Ok(None);
        }
        self.named(name, text, "local")
    }
}
