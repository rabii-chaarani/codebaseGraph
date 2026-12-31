use super::*;
impl File<'_> {
    // Dummy arguments may also have a type declaration. Preserve the
    // argument as the definition instead of counting its type twice.
    pub(super) fn procedure_local(
        &self,
        f: usize,
        name: &str,
        r: &mut Request,
    ) -> Result<Option<Resolution>> {
        let mut found = None;
        for i in f + 1..self.nodes[f].subtree_end {
            check_cancel()?;
            if !r.budget.charge(0) {
                return Ok(Some(Resolution::missing(Incomplete)));
            }
            let kind = match self.local_role(i, name) {
                Err(status) => return Ok(Some(Resolution::missing(status))),
                Ok(None) => continue,
                Ok(Some(k)) => k,
            };
            match (found, kind) {
                (Some((_, "parameter")), "local") if self.language == "fortran" => continue,
                (Some(_), _) => return Ok(Some(Resolution::missing(Ambiguous))),
                (None, _) => found = Some((i, kind)),
            }
        }
        Ok(found.map(|(n, k)| self.binding(n, k)))
    }
}
