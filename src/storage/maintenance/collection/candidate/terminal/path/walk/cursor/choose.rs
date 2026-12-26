mod name;

use super::super::super::super::super::io;
use super::{CandidateError, RootedDirectory, Walk};

pub(super) struct Name {
    pub(super) bytes: [u8; 255],
    pub(super) len: usize,
}

impl Walk {
    pub(super) fn choose(
        &mut self,
        root: &RootedDirectory,
        depth: usize,
    ) -> Result<Option<Name>, CandidateError> {
        let mut name = Name {
            bytes: [0; 255],
            len: 0,
        };
        let previous = &self.last[depth][..usize::from(self.lens[depth])];
        let directory = if depth == 0 {
            root
        } else {
            self.dirs[depth - 1].as_ref().unwrap()
        };
        directory
            .visit_directories(&mut self.scratch, &mut |candidate| {
                if name.accepts(candidate, previous)
                    && directory.open_directory_readonly(candidate).is_ok()
                {
                    name.bytes[..candidate.len()].copy_from_slice(candidate);
                    name.len = candidate.len();
                }
                Ok(())
            })
            .map_err(io)?;
        Ok((name.len != 0).then_some(name))
    }
}
