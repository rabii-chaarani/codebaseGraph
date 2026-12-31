use super::*;
impl File<'_> {
    pub(super) fn var_operand(&self, i: usize) -> Option<bool> {
        let args = self.nodes[i].parent?;
        let call = self.nodes[args].parent?;
        let function = self.children(call).next()?;
        let first = self
            .children(args)
            .find(|&j| self.nodes[j].kind != "comment")?;
        Some(
            i == first
                && self.nodes[call].kind == "call_expression"
                && self.literal(function)?.eq_ignore_ascii_case("var"),
        )
    }
}
