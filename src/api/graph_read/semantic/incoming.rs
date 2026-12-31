use super::*;
use reverse::Reverse;
use serde_json::json;
impl Reverse<'_> {
    pub fn record(
        &mut self,
        r: &mut Request,
        file: &File<'_>,
        i: usize,
        hit: &SyntaxHit,
        level: usize,
    ) -> Result<()> {
        let site = file.site(i);
        let resolution = file.lookup(i, r)?;
        match resolution.definition {
            Some(found) if found.id != hit.id => (),
            Some(_) if !self.calls => self
                .references
                .push(json!({"site":site,"evidence":resolution.evidence})),
            Some(_) => self.caller(r, file, i, hit, level)?,
            None => self
                .walk
                .issue(site, resolution.reason("uncertain_reference")),
        }
        Ok(())
    }
}
