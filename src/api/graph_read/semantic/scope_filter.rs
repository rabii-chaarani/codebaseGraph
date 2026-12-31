use super::*;
use reverse::Reverse;
impl Reverse<'_> {
    // Inventory paths use repository separators. Compare entire components
    // so a request for src never includes a sibling named src2.
    pub fn includes(&self, path: &str) -> bool {
        self.scope == "."
            || path == self.scope
            || path
                .strip_prefix(self.scope)
                .is_some_and(|suffix| suffix.starts_with('/'))
    }
}
impl Reverse<'_> {
    pub fn is_usage(&self, file: &File<'_>, i: usize) -> bool {
        if self.calls {
            return file.parent_kind(i) == "call" && file.nodes[i].field == Some("function");
        }
        !file
            .ancestors(i)
            .any(|p| file.nodes[p].kind == "import_from_statement")
    }
}
