use super::*;
impl File<'_> {
    // Only a directly declared module binding qualifies. Never recursively
    // resolve another import, including a re-export back to the origin.
    pub(super) fn export(&self, text: &str, budget: &mut Budget) -> Result<Resolution> {
        if !budget.accepts(&self.nodes)? {
            return Ok(Resolution::missing(Incomplete));
        }
        if self.language != "python" || self.nodes[0].has_error {
            return Ok(Resolution::missing(Unsupported));
        }
        Ok(match self.scan(0, text, budget)? {
            Err(status) => Resolution::missing(status),
            Ok(None) => Resolution::missing(Unresolved),
            Ok(Some((i, "function" | "assignment"))) if self.direct(i) => {
                self.binding(i, "explicit_import")
            }
            _ => Resolution::missing(Unsupported),
        })
    }

    fn direct(&self, i: usize) -> bool {
        self.ancestors(i).all(|p| {
            matches!(
                self.nodes[p].kind,
                "module" | "expression_statement" | "assignment" | "function_definition"
            )
        })
    }
}
