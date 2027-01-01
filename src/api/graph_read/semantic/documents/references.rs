use super::*;
use reverse::Reverse;
impl Reverse<'_> {
    // start() already proved uniqueness in this exact document. Reuse that
    // proof for every reference rather than scanning the file per occurrence.
    pub(in super::super) fn document_references(
        &mut self,
        r: &mut Request,
        file: &File<'_>,
        hit: &SyntaxHit,
    ) -> Result<bool> {
        let status = file.fragment_status(r)?;
        for i in 0..file.nodes.len() {
            if !self.available(r, file, i)? {
                return Ok(false);
            }
            if self.document_use(file, i, hit.preview.as_deref(), status) {
                self.references
                    .push(serde_json::json!({"site":file.site(i),"evidence":file.evidence()}));
            }
        }
        Ok(true)
    }
}
impl Reverse<'_> {
    pub(in super::super) fn includes_target(
        &self,
        path: &str,
        language: &str,
        hit: &SyntaxHit,
    ) -> bool {
        self.includes(path, language, &hit.language) && (!local(language) || path == hit.id.path)
    }
}
