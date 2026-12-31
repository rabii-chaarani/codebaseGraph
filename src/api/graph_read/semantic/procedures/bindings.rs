use super::*;
mod intrinsic;
impl File<'_> {
    pub(super) fn fortran_binding(
        &self,
        owner: usize,
        i: usize,
        name: &str,
        r: &mut Request,
    ) -> Result<Resolution> {
        if let Some(binding) = self.procedure_local(owner, name, r)? {
            return Ok(binding);
        }
        if !self.direct_operand(i) {
            return Ok(Resolution::missing(Unresolved));
        }
        if intrinsic::intrinsic(name) {
            return Ok(Resolution::missing(Unsupported));
        }
        let kind = if self.parent_kind(i) == "subroutine_call" {
            "subroutine"
        } else {
            "function"
        };
        self.procedure_target(owner, Some((name, kind)), r)
    }
}
impl File<'_> {
    pub(super) fn wat_binding(
        &self,
        owner: usize,
        i: usize,
        name: &str,
        r: &mut Request,
    ) -> Result<Resolution> {
        if self.direct_operand(i) {
            return self.procedure_target(owner, Some((name, "module_field_func")), r);
        }
        let parent = self.nodes[i].parent.unwrap();
        if !self.local_instruction(parent) {
            return Ok(Resolution::missing(Unsupported));
        }
        Ok(self
            .procedure_local(owner, name, r)?
            .unwrap_or_else(|| Resolution::missing(Unresolved)))
    }
}
