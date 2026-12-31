use super::*;
use reverse::Reverse;
impl Reverse<'_> {
    pub fn start(&mut self, file: &File<'_>, i: usize, r: &mut Request) -> Result<()> {
        if self.calls && file.function(i).is_none() {
            self.walk.issue(file.site(i), "unproven_function");
            return Ok(());
        }
        let index = file.function_name(i).unwrap_or(i);
        let resolution = file.lookup(index, r)?;
        match resolution.definition {
            Some(hit) if hit.id.ordinal == index && hit.id.path == file.path => {
                self.walk.enqueue(hit, 1)
            }
            _ => self.walk.issue(file.site(i), "unproven_declaration"),
        }
        Ok(())
    }
}

impl Reverse<'_> {
    pub fn available(&mut self, r: &mut Request, file: &File<'_>, i: usize) -> Result<bool> {
        check_cancel()?;
        let n = self.walk.edges.len() + self.references.len() + self.walk.issues.len();
        if n >= self.walk.limit {
            self.walk.issue(file.site(i), "limit");
            return Ok(false);
        }
        if !r.budget.charge(0) {
            self.walk.issue(file.site(i), "budget");
            return Ok(false);
        }
        Ok(true)
    }
}
