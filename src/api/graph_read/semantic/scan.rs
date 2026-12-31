use super::*;
use python::Candidate;
impl File<'_> {
    // Python locals bind throughout the function, including before assignment.
    // Scan past the use site and reject multiple possible definitions.
    pub(super) fn scan(&self, scope: usize, text: &str, budget: &mut Budget) -> Result<Candidate> {
        let mut found = None;
        for (count, i) in self.local_nodes(scope).enumerate() {
            if count % 128 == 0 {
                check_cancel()?;
                if !budget.charge(0) {
                    return Ok(Err(Incomplete));
                }
            }
            match self.candidate(i, text) {
                Err(status) => return Ok(Err(status)),
                Ok(Some(item)) if found.replace(item).is_some() => return Ok(Err(Ambiguous)),
                _ => (),
            }
        }
        Ok(Ok(found))
    }
}
