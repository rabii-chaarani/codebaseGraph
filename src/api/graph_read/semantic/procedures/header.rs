use super::*;
impl File<'_> {
    pub(in super::super) fn procedure_id(&self, i: usize) -> Option<usize> {
        if self.procedure_kind(i) {
            return Some(i);
        }
        let f = self.procedure_owner(i)?;
        (self.procedure_name(f) == Some(i)
            || matches!(
                self.nodes[i].kind,
                "function_statement" | "subroutine_statement" | "program_statement"
            ))
        .then_some(f)
    }
    pub(in super::super) fn procedure_owner(&self, i: usize) -> Option<usize> {
        self.ancestors(i).find(|&p| self.procedure_kind(p))
    }
    fn procedure_kind(&self, i: usize) -> bool {
        matches!(
            self.nodes[i].kind,
            "function" | "subroutine" | "program" | "module_field_func"
        )
    }
    pub(in super::super) fn procedure_name(&self, f: usize) -> Option<usize> {
        let head = self.children(f).next()?;
        if self.language == "webassembly" {
            return binding::name(&self.nodes[head]).map(|_| head);
        }
        self.children(head).find(|&n| self.nodes[n].kind == "name")
    }
}
