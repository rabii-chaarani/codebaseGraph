use super::*;
impl File<'_> {
    // The snapshot does not carry the document URL. Any base href may
    // change fragment resolution, even when it follows the link in source.
    pub(super) fn fragment_status(&self, r: &mut Request) -> Result<ResolutionStatus> {
        if self.language != "html" {
            return Ok(Resolved);
        }
        for (i, n) in self.nodes.iter().enumerate() {
            if i % 128 == 0 {
                check_cancel()?;
                if !r.budget.charge(0) {
                    return Ok(Incomplete);
                }
            }
            if n.kind == "attribute_name"
                && self
                    .attribute_names(i)
                    .is_some_and(|(tag, name)| tag == "base" && name == "href")
            {
                return Ok(Unsupported);
            }
        }
        Ok(Resolved)
    }
}
