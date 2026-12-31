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
        let Some(names) = self.covered(r, file, hit)? else {
            return Ok(true);
        };
        for (i, node) in file.nodes.iter().enumerate() {
            if !self.available(r, file, i)? {
                return Ok(false);
            }
            if !binding::identifier(node) {
                continue;
            }
            let Some(name) = binding::name(node) else {
                self.walk.issue(file.site(i), "incomplete_name");
                continue;
            };
            if names.contains(name) && file.site(i) != hit.id && self.is_usage(file, i) {
                self.record(r, file, i, hit, level)?;
            }
        }
        Ok(true)
    }
}
