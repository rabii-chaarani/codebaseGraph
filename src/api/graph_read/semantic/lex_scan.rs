use super::python::Candidate;
use super::*;
impl File<'_> {
    // Skip sibling bodies and descendant scopes, never their declarations.
    pub(super) fn lex_scan(
        &self,
        scope: usize,
        text: &str,
        site: usize,
        b: &mut Budget,
    ) -> Result<Candidate> {
        let mut found = None;
        let mut i = scope + 1;
        while i < self.nodes[scope].subtree_end {
            check_cancel()?;
            if !b.charge(0) {
                return Ok(Err(Incomplete));
            }
            match self.declaration(i, text, site) {
                Err(reason) => return Ok(Err(reason)),
                Ok(Some(value)) if found.replace(value).is_some() => return Ok(Err(Ambiguous)),
                _ => (),
            }
            let node = &self.nodes[i];
            i = if scope_kind(node.kind) {
                node.subtree_end
            } else {
                i + 1
            };
        }
        Ok(Ok(found))
    }
}
pub(super) fn scope_kind(kind: &str) -> bool {
    matches!(kind, "program" | "function_declaration" | "statement_block")
}
