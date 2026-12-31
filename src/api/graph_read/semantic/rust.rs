use super::*;
use python::Candidate;

impl File<'_> {
    pub(super) fn rust_candidate(
        &self,
        i: usize,
        text: &str,
        scope: usize,
        site: usize,
    ) -> Candidate {
        match self.nodes[i].kind {
            "function_item" if scope == 0 => {
                let n = self.function_name(i).ok_or(Unsupported)?;
                Ok((binding::name(&self.nodes[n]).ok_or(Unsupported)? == text)
                    .then_some((n, "function")))
            }
            "parameter" if self.owns_parameter(i, scope) => {
                self.simple(i, "pattern", text, "parameter")
            }
            "let_declaration" => self.rust_local(i, text, site),
            "use_declaration" => {
                let entry = self.rust_import(i).ok_or(Unsupported)?;
                Ok((entry.local == text).then_some((i, "import")))
            }
            kind if unsupported(kind) => Err(Unsupported),
            _ => Ok(None),
        }
    }
}
fn unsupported(k: &str) -> bool {
    matches!(
        k,
        "attribute_item"
            | "inner_attribute_item"
            | "macro_invocation"
            | "macro_definition"
            | "const_item"
            | "static_item"
            | "function_item"
            | "struct_item"
            | "extern_crate_declaration"
            | "foreign_mod_item"
            | "type_parameters"
    )
}
