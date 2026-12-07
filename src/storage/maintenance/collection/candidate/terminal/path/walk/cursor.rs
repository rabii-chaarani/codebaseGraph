mod ascend;
mod choose;
mod descend;

use super::{CandidateError, FileIdentity, RootedDirectory, Walk};

pub(super) enum Step {
    Found,
    Done,
    Continue,
}

impl Walk {
    pub(super) fn next(
        &mut self,
        root: &RootedDirectory,
        depth: &mut usize,
        wanted: FileIdentity,
    ) -> Result<Step, CandidateError> {
        let Some(name) = self.choose(root, *depth)? else {
            return Ok(self.ascend(depth));
        };
        self.descend(root, depth, wanted, name)
    }
}
