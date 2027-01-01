use super::*;
use reverse::Reverse;
impl Reverse<'_> {
    pub fn inspect(
        &mut self,
        r: &mut Request,
        file: &File<'_>,
        hit: &SyntaxHit,
        level: usize,
    ) -> Result<bool> {
        if documents::local(file.language) {
            return self.document_references(r, file, hit);
        }
        let Some(names) = self.covered(r, file, hit)? else {
            return Ok(true);
        };
        for i in 0..file.nodes.len() {
            if !self.available(r, file, i)? {
                return Ok(false);
            }
            let Some(name) = self.read_name(file, i) else {
                continue;
            };
            if file.label_matches(&names, name) && file.site(i) != hit.id && self.is_usage(file, i)
            {
                self.record(r, file, i, hit, level)?;
            }
        }
        Ok(true)
    }
}
