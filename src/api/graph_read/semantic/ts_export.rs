use super::*;
impl File<'_> {
    pub(super) fn named_export(&self, n: usize) -> bool {
        let Some(f) = self.function(n) else {
            return false;
        };
        let Some(p) = self.nodes[f].parent else {
            return false;
        };
        let export = &self.nodes[p];
        export.kind == "export_statement"
            && export.parent == Some(0)
            && self.nodes[f].bytes.start <= export.bytes.start + 10
    }
}
