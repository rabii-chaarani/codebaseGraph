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

impl File<'_> {
    // A nested function's defaults run before entering its body. A walrus in
    // the header can bind a local in the enclosing scope even for a sibling.
    pub(super) fn binds_in_header(&self, i: usize) -> bool {
        self.nodes[i + 1..self.nodes[i].subtree_end]
            .iter()
            .take_while(|node| node.field != Some("body") || node.parent != Some(i))
            .any(|node| node.kind == "named_expression")
    }
}
