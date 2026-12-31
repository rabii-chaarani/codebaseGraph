use super::*;
use python::Candidate;

impl File<'_> {
    pub(super) fn declaration(&self, i: usize, text: &str, scope: usize) -> Candidate {
        if self.js_formal(i, scope) {
            return self.js_parameter(i, text);
        }
        match self.nodes[i].kind {
            "statement_block" | "switch_body" if self.hoists_var(i) => Err(Unsupported),
            "function_declaration" => self.simple(i, "name", text, "function"),
            "required_parameter" if self.owns_parameter(i, scope) => {
                self.simple(i, "pattern", text, "parameter")
            }
            "variable_declarator" => self.simple(i, "name", text, "local"),
            "import_statement" => {
                let entry = self.ts_import(i).ok_or(Unsupported)?;
                Ok((entry.local == text).then_some((i, "import")))
            }
            "variable_declaration"
            | "optional_parameter"
            | "class_declaration"
            | "enum_declaration"
            | "generator_function_declaration"
            | "internal_module"
            | "ambient_declaration"
            | "function_signature"
            | "import_alias"
            | "for_statement"
            | "for_in_statement" => Err(Unsupported),
            _ => Ok(None),
        }
    }
}

// A nested block can contain function-scoped var declarations.
// A skipped block cannot prove the absence of this kind of shadowing.
impl File<'_> {
    pub(super) fn hoists_var(&self, i: usize) -> bool {
        self.nodes[i + 1..self.nodes[i].subtree_end]
            .iter()
            .any(|n| n.kind == "variable_declaration")
    }
}
