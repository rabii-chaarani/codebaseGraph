use super::*;
impl File<'_> {
    pub(super) fn procedure_target(
        &self,
        f: usize,
        requested: Option<(&str, &str)>,
        r: &mut Request,
    ) -> Result<Resolution> {
        let Some((name, kind)) = requested.or_else(|| self.header(f)) else {
            return Ok(Resolution::missing(Unsupported));
        };
        if !matches!(self.parent_kind(f), "translation_unit" | "module") {
            return Ok(Resolution::missing(Unsupported));
        }
        let mut found = None;
        for p in self.children(self.nodes[f].parent.unwrap()) {
            check_cancel()?;
            if !r.budget.charge(0) {
                return Ok(Resolution::missing(Incomplete));
            }
            let same = self
                .header(p)
                .is_some_and(|(l, k)| k == kind && self.equal(l, name));
            if same && found.replace(p).is_some() {
                return Ok(Resolution::missing(Ambiguous));
            }
        }
        Ok(match found.and_then(|p| self.procedure_name(p)) {
            Some(n) => self.binding(n, "function"),
            None => Resolution::missing(Unresolved),
        })
    }
}
