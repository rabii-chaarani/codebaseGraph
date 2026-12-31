use super::python::Candidate;
use super::*;
impl File<'_> {
    // Skip sibling bodies and descendant scopes, never their declarations.
    pub(super) fn lex_scan(&self, scope: usize, text: &str, b: &mut Budget) -> Result<Candidate> {
        let mut found = None;
        let mut i = scope + 1;
        while i < self.nodes[scope].subtree_end {
            check_cancel()?;
            if !b.charge(0) {
                return Ok(Err(Incomplete));
            }
            match self.declaration(i, text, scope) {
                Err(reason) => return Ok(Err(reason)),
                Ok(Some(value)) if found.replace(value).is_some() => return Ok(Err(Ambiguous)),
                _ => (),
            }
            let node = &self.nodes[i];
            i = if isolated(node.kind) {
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

// Parameters of expressions and signatures are private to their owner.
fn isolated(kind: &str) -> bool {
    scope_kind(kind)
        || matches!(
            kind,
            "arrow_function"
                | "function_expression"
                | "function_type"
                | "constructor_type"
                | "method_definition"
                | "method_signature"
                | "type_annotation"
                | "type_alias_declaration"
                | "interface_declaration"
        )
}
