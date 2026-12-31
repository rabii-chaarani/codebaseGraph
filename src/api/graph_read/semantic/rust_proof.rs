use super::*;
use python::Candidate;
impl File<'_> {
    // A let binding starts after its initializer. Later declarations in
    // the same block shadow it only once their initializer has ended.
    pub(super) fn rust_local(&self, i: usize, text: &str, site: usize) -> Candidate {
        if site != i + 1 && site < self.nodes[i].subtree_end {
            return Ok(None);
        }
        self.simple(i, "pattern", text, "local")
    }
    pub(super) fn public_rust(&self, n: usize) -> bool {
        let v = &self.nodes[n - 1];
        v.kind == "visibility_modifier" && v.bytes.len() == 3
    }
}
