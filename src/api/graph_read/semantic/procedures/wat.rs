use super::*;
impl File<'_> {
    pub(super) fn wat_call(&self, i: usize) -> Option<usize> {
        if self.opcode(i) != Some("call") {
            return None;
        }
        self.operands(i)
            .nth(1)
            .filter(|&n| self.nodes[n].kind == "identifier")
    }
    pub(super) fn opcode(&self, i: usize) -> Option<&str> {
        let node = &self.nodes[self.operands(i).next()?];
        let op = node.preview.as_deref()?;
        (node.kind == "instr_name" && op.len() == node.bytes.len()).then_some(op)
    }
}

impl File<'_> {
    pub(super) fn local_instruction(&self, parent: usize) -> bool {
        match self.nodes[parent].kind {
            "param" | "local" => true,
            "plain_instr" => matches!(
                self.opcode(parent),
                Some("local.get" | "local.set" | "local.tee")
            ),
            _ => false,
        }
    }
}
