use super::*;
impl File<'_> {
    pub(super) fn css_role(&self, i: usize) -> Option<Role<'_>> {
        let text = self.literal(i)?;
        if !tokens::simple(text.strip_prefix("--")?) {
            return None;
        }
        match (self.nodes[i].kind, self.parent_kind(i)) {
            ("property_name", "declaration") => Some(Role::Declaration(text)),
            ("plain_value", "arguments") if self.var_operand(i)? => Some(Role::Reference(text)),
            _ => None,
        }
    }
}
