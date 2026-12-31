use super::*;
impl File<'_> {
    pub(in super::super) fn c_function(&self, i: usize) -> Option<usize> {
        let n = &self.nodes[i];
        if n.kind == "function_definition" {
            return Some(i);
        }
        let f = self.nodes[n.parent?].parent?;
        (self.nodes[f].kind == "function_definition" && self.c_name(f) == Some(i)).then_some(f)
    }
    pub(in super::super) fn c_name(&self, f: usize) -> Option<usize> {
        let declarator = self.field_child(f, "declarator")?;
        if self.nodes[declarator].kind != "function_declarator" {
            return None;
        }
        let n = self.field_child(declarator, "declarator")?;
        (self.nodes[n].kind == "identifier").then_some(n)
    }
}
