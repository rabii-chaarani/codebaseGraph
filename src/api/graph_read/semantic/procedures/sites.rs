use super::*;
impl File<'_> {
    pub(in super::super) fn is_call(&self, i: usize) -> bool {
        match self.nodes[i].kind {
            "call" | "call_expression" | "subroutine_call" => true,
            "plain_instr" => matches!(
                self.opcode(i),
                Some(
                    "call" | "call_indirect" | "return_call" | "return_call_indirect" | "call_ref"
                )
            ),
            _ => false,
        }
    }
    pub(in super::super) fn call_target(&self, i: usize) -> Option<usize> {
        match self.language {
            "webassembly" => self.wat_call(i),
            "fortran" => self
                .children(i)
                .next()
                .filter(|&n| self.nodes[n].kind == "identifier"),
            _ => self.field_child(i, "function"),
        }
    }
}

impl File<'_> {
    pub(in super::super) fn direct_operand(&self, i: usize) -> bool {
        let Some(p) = self.nodes[i].parent else {
            return false;
        };
        self.is_call(p) && self.call_target(p) == Some(i)
    }
}
