use super::*;
use reverse::Reverse;
use std::collections::BTreeSet;
impl Reverse<'_> {
    pub fn covered<'a>(
        &mut self,
        r: &mut Request,
        file: &'a File<'_>,
        hit: &'a SyntaxHit,
    ) -> Result<Option<BTreeSet<&'a str>>> {
        if file.language != "python" {
            return Ok(None);
        }
        if file.nodes[0].has_error {
            self.walk.issue(file.site(0), "parse_error");
            return Ok(None);
        }
        let names = file.labels(hit.preview.as_deref().unwrap(), r)?;
        if names.is_none() {
            let reason = if r.budget.charge(0) {
                "unsupported_import"
            } else {
                "budget"
            };
            self.walk.issue(file.site(0), reason);
        }
        Ok(names)
    }
}
