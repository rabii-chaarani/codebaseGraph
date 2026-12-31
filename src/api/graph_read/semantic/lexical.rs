use super::*;
use lex_scan::scope_kind;

impl File<'_> {
    // A lexical declaration belongs to its enclosing block. Parameters
    // belong to the function, whose own name lives in the outer scope.
    pub(super) fn lexical(&self, i: usize, r: &mut Request) -> Result<Resolution> {
        let Some(text) = binding::name(&self.nodes[i]).filter(|_| !self.markup(i)) else {
            return Ok(Resolution::missing(Unsupported));
        };
        if self
            .ancestors(i)
            .any(|p| self.nodes[p].has_error || self.excluded_scope(p))
        {
            return Ok(Resolution::missing(Unsupported));
        }
        for scope in self
            .ancestors(i)
            .filter(|&p| scope_kind(self.nodes[p].kind))
            .filter(|&p| self.function(i) != Some(p))
        {
            match self.lex_scan(scope, text, i, &mut r.budget)? {
                Err(reason) => return Ok(Resolution::missing(reason)),
                Ok(Some((n, "import"))) => return self.sibling(n, r),
                Ok(Some((n, kind))) => return Ok(self.binding(n, kind)),
                Ok(None) => (),
            }
        }
        Ok(Resolution::missing(Unresolved))
    }
}
pub(super) fn excluded(kind: &str) -> bool {
    matches!(
        kind,
        "arrow_function"
            | "function_type"
            | "constructor_type"
            | "method_signature"
            | "type_alias_declaration"
            | "interface_declaration"
            | "function_expression"
            | "method_definition"
            | "class_declaration"
            | "catch_clause"
            | "with_statement"
            | "generator_function"
            | "generator_function_declaration"
            | "class"
            | "for_statement"
            | "for_in_statement"
            | "import_statement"
            | "type_annotation"
            | "export_specifier"
            | "object_pattern"
            | "array_pattern"
            | "internal_module"
    )
}
