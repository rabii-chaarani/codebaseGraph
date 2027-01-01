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
            match self.scoped_candidate(i, text, scope, site) {
                Err(reason) => return Ok(Err(reason)),
                Ok(Some(value @ (_, "local"))) if self.language == "rust" => found = Some(value),
                Ok(Some(value)) if found.replace(value).is_some() => return Ok(Err(Ambiguous)),
                _ => (),
            }
            let node = &self.nodes[i];
            i = if self.isolated(node.kind) {
                node.subtree_end
            } else {
                i + 1
            };
        }
        Ok(Ok(found))
    }
}
pub(super) fn scope_kind(kind: &str) -> bool {
    matches!(
        kind,
        "program"
            | "function_declaration"
            | "statement_block"
            | "switch_body"
            | "source_file"
            | "block"
            | "function_item"
            | "translation_unit"
            | "function_definition"
            | "compound_statement"
    )
}
