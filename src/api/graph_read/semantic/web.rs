use super::*;
use python::Candidate;
impl File<'_> {
    pub(super) fn js_formal(&self, i: usize, scope: usize) -> bool {
        self.language == "javascript" && self.owns_parameter(i, scope)
    }
    pub(super) fn web_language(&self) -> bool {
        matches!(self.language, "typescript" | "javascript" | "tsx")
    }

    // JSX tag spellings are not bare value reads. Expression containers
    // still use the enclosing scope, including inside JSX attributes.
    pub(super) fn markup(&self, i: usize) -> bool {
        self.web_language()
            && self
                .ancestors(i)
                .map(|p| self.nodes[p].kind)
                .take_while(|kind| *kind != "jsx_expression")
                .any(|kind| {
                    matches!(
                        kind,
                        "jsx_opening_element"
                            | "jsx_closing_element"
                            | "jsx_self_closing_element"
                            | "jsx_attribute"
                    )
                })
    }

    // The JS grammar puts plain identifiers directly in formal_parameters.
    // A pattern or default could shadow an outer binding.
    pub(super) fn js_parameter(&self, i: usize, text: &str) -> Candidate {
        let name = binding::name(&self.nodes[i]).ok_or(Unsupported)?;
        Ok((name == text).then_some((i, "parameter")))
    }
}
