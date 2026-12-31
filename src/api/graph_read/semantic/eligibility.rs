use super::*;
// Attribute selectors and keyword names are not ordinary lexical reads.
impl File<'_> {
    pub(super) fn unsupported(&self, i: usize) -> bool {
        if self.language != "python" || self.nodes[0].has_error {
            return true;
        }
        let node = &self.nodes[i];
        if node.field == Some("attribute") {
            return true;
        }
        if self.parent_kind(i) == "keyword_argument" && node.field == Some("name") {
            return true;
        }
        self.ancestors(i)
            .any(|p| python::complex(self.nodes[p].kind))
    }
}
