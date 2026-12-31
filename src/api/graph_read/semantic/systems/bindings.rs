use super::*;
impl File<'_> {
    // A plain C declarator is visible in its initializer. Reject compound
    // patterns and pointers instead of assigning their names to a function.
    pub(super) fn c_local(&self, i: usize, text: &str, site: usize) -> Candidate {
        let d = self.field_child(i, "declarator").ok_or(Unsupported)?;
        let name = if self.nodes[d].kind == "init_declarator" {
            self.field_child(d, "declarator").ok_or(Unsupported)?
        } else {
            d
        };
        if name > site {
            return Ok(None);
        }
        self.named(name, text, "local")
    }
    pub(super) fn system_parameter(&self, i: usize, text: &str) -> Candidate {
        let field = if self.c_family() {
            "declarator"
        } else {
            "name"
        };
        if let Some(n) = self.field_child(i, field) {
            return self.named(n, text, "parameter");
        }
        if self.children(i).any(|n| self.nodes[n].field == Some(field)) {
            return Err(Unsupported);
        }
        Ok(None)
    }
}
