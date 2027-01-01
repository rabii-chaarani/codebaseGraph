use super::*;
impl File<'_> {
    pub(super) fn unique_declaration(&self, name: &str, r: &mut Request) -> Result<Resolution> {
        let mut found = None;
        for i in 0..self.nodes.len() {
            if i % 128 == 0 {
                check_cancel()?;
                if !r.budget.charge(0) {
                    return Ok(Resolution::missing(Incomplete));
                }
            }
            if matches!(self.role(i),Some(Role::Declaration(text)) if text==name)
                && found.replace(i).is_some()
            {
                return Ok(Resolution::missing(Ambiguous));
            }
        }
        Ok(match found {
            Some(i) => self.binding(i, self.evidence()),
            None => Resolution::missing(Unresolved),
        })
    }
}
