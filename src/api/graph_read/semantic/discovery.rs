use super::*;
use reverse::Reverse;
impl Reverse<'_> {
    pub fn search(&mut self, r: &mut Request) -> Result<()> {
        while let Some((hit, level)) = self.walk.queue.pop_front() {
            for path in r.snapshot.paths() {
                check_cancel()?;
                if !r.budget.charge(0) {
                    self.walk.issue(hit.id, "budget");
                    return Ok(());
                }
                if !self.includes(path) {
                    continue;
                }
                let Some(file) = r.load(path)? else {
                    self.walk.issue(hit.id, "budget");
                    return Ok(());
                };
                if !self.inspect(r, &file, &hit, level)? {
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}
