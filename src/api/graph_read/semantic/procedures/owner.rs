use super::*;
impl File<'_> {
    pub(in super::super) fn caller_name(&self, i: usize) -> Option<usize> {
        if self.procedural() {
            return self.procedure_name(self.procedure_owner(i)?);
        }
        let body = self
            .ancestors(i)
            .take_while(|&p| self.nodes[p].kind != "function_declaration")
            .find(|&p| self.is_body(p))?;
        self.function_name(self.nodes[body].parent?)
    }
}

impl File<'_> {
    pub(in super::super) fn function_name(&self, i: usize) -> Option<usize> {
        let f = self.function(i)?;
        if self.procedural() {
            return self.procedure_name(f);
        }
        if self.c_family() {
            return self.c_name(f);
        }
        (f + 1..self.nodes[f].subtree_end)
            .find(|&n| self.nodes[n].parent == Some(f) && self.nodes[n].field == Some("name"))
    }
}
