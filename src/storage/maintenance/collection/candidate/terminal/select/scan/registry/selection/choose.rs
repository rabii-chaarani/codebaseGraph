mod predicate;

use super::super::super::super::super::super::io;
use super::{CandidateError, RootedDirectory, Selection};

impl Selection<'_> {
    pub(super) fn choose(
        &mut self,
        root: &RootedDirectory,
    ) -> Result<([u8; 255], usize), CandidateError> {
        let mut chosen = [0; 255];
        let mut len = 0;
        let applies = predicate::Applies {
            kind: self.kind,
            after: self.after,
            pass: self.pass,
            previous: &self.previous[..self.length],
        };
        let cancel = self.cancel;
        root.visit_entries(&mut self.scratch, &mut |name| {
            if cancel() {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            if applies.matches(name, &chosen[..len]) && root.open_directory_readonly(name).is_ok() {
                chosen[..name.len()].copy_from_slice(name);
                len = name.len();
            }
            Ok(())
        })
        .map_err(io)?;
        Ok((chosen, len))
    }
}
