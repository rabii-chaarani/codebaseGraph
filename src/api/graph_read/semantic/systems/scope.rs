use super::*;
impl File<'_> {
    pub(in super::super) fn system_candidate(
        &self,
        i: usize,
        text: &str,
        scope: usize,
        site: usize,
    ) -> Candidate {
        match self.nodes[i].kind {
            "function_declaration" | "function_definition" if scope == 0 => {
                let n = self.function_name(i).ok_or(Unsupported)?;
                if self.c_family() && site < n {
                    return Ok(None);
                }
                self.named(n, text, "function")
            }
            "parameter_declaration" if self.signature_parameter(i, scope) => {
                self.system_parameter(i, text)
            }
            "declaration" => self.c_local(i, text, site),
            "var_spec" | "short_var_declaration" => self.go_local(i, text, site),
            kind if exclude::uncertain(kind) => Err(Unsupported),
            _ => Ok(None),
        }
    }
}
