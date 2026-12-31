use super::*;
use reverse::Reverse;
impl Reverse<'_> {
    // Inventory paths use repository separators. Compare entire components
    // so a request for src never includes a sibling named src2.
    pub fn includes(&self, path: &str, language: &str, expected: &str) -> bool {
        if language != expected {
            return false;
        }
        self.scope == "."
            || path == self.scope
            || path
                .strip_prefix(self.scope)
                .is_some_and(|suffix| suffix.starts_with('/'))
    }
}
impl Reverse<'_> {
    pub fn is_usage(&self, file: &File<'_>, i: usize) -> bool {
        if file.markup(i) {
            return false;
        }
        if self.calls {
            return matches!(file.parent_kind(i), "call" | "call_expression")
                && file.nodes[i].field == Some("function");
        }
        !file.ancestors(i).any(|p| {
            matches!(
                file.nodes[p].kind,
                "import_from_statement" | "import_statement" | "use_declaration" | "enum_variant"
            )
        })
    }
}
impl Reverse<'_> {
    // Stop before another issue or match is emitted. A truncation flag
    // reports the cutoff without spending a slot on a synthetic issue.
    pub fn full(&mut self) -> bool {
        self.truncated = self.walk.edges.len() + self.references.len() + self.walk.issues.len()
            >= self.walk.limit;
        self.truncated
    }
}
