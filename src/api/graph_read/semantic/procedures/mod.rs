use super::*;
mod bindings;
mod header;
mod locals;
mod owner;
mod roles;
mod sites;
mod symbols;
mod wat;
impl File<'_> {
    pub(super) fn label_matches(
        &self,
        names: &std::collections::BTreeSet<&str>,
        text: &str,
    ) -> bool {
        if self.language == "fortran" {
            names.iter().any(|n| n.eq_ignore_ascii_case(text))
        } else {
            names.contains(text)
        }
    }
    pub(super) fn procedural(&self) -> bool {
        matches!(self.language, "fortran" | "webassembly")
    }
    pub(super) fn procedure_lookup(&self, i: usize, r: &mut Request) -> Result<Resolution> {
        if self.nodes[0].has_error {
            return Ok(Resolution::missing(Unsupported));
        }
        if let Some(f) = self.procedure_id(i) {
            return self.procedure_target(f, None, r);
        }
        let Some(name) = binding::name(&self.nodes[i]) else {
            return Ok(Resolution::missing(Unsupported));
        };
        let Some(owner) = self.procedure_owner(i) else {
            return Ok(Resolution::missing(Unsupported));
        };
        if self.language == "webassembly" {
            self.wat_binding(owner, i, name, r)
        } else {
            self.fortran_binding(owner, i, name, r)
        }
    }
}

mod candidate;

impl File<'_> {
    pub(super) fn uncertain_site(&self, i: usize) -> bool {
        self.procedural() && self.is_call(i) && self.call_target(i).is_none()
    }
}
