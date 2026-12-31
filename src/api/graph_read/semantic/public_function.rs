use super::*;
impl File<'_> {
    pub(super) fn public_function(
        &self,
        text: &str,
        lang: &str,
        b: &mut Budget,
    ) -> Result<Resolution> {
        if self.language != lang || self.nodes[0].has_error {
            return Ok(Resolution::missing(Unsupported));
        }
        Ok(match self.lex_scan(0, text, 0, b)? {
            Ok(Some((n, "function"))) if self.direct_export(n) => {
                self.binding(n, "explicit_import")
            }
            Ok(None) => Resolution::missing(Unresolved),
            Err(reason) => Resolution::missing(reason),
            _ => Resolution::missing(Unsupported),
        })
    }
}
