use super::*;
impl File<'_> {
    pub(super) fn equal(&self, a: &str, b: &str) -> bool {
        if self.language == "fortran" {
            a.eq_ignore_ascii_case(b)
        } else {
            a == b
        }
    }
    pub(super) fn local_role(
        &self,
        i: usize,
        name: &str,
    ) -> std::result::Result<Option<&'static str>, ResolutionStatus> {
        let node = &self.nodes[i];
        if unsupported(node.kind) {
            return Err(Unsupported);
        }
        if node.kind != "identifier" {
            return Ok(None);
        }
        let Some(text) = binding::name(node) else {
            return Err(Unsupported);
        };
        if !self.equal(name, text) {
            return Ok(None);
        }
        Ok(match self.parent_kind(i) {
            "param" | "parameters" => Some("parameter"),
            "local" | "function_result" => Some("local"),
            "variable_declaration" if node.field == Some("declarator") => Some("local"),
            _ => None,
        })
    }
}

fn unsupported(kind: &str) -> bool {
    matches!(
        kind,
        "use_statement"
            | "internal_procedures"
            | "interface"
            | "block_construct"
            | "associate_statement"
            | "external_statement"
            | "variable_modification"
            | "type_qualifier"
            | "procedure"
            | "procedure_declaration"
            | "procedure_attribute"
            | "intrinsic_statement"
            | "init_declarator"
            | "pointer_init_declarator"
            | "procedure_statement"
            | "sized_declarator"
    )
}
