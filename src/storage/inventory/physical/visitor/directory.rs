use std::io;

use crate::storage::locks::RootedDirectory;

use super::super::MAX_DEPTH;
use super::{Problem, Visitor};

impl Visitor<'_, '_> {
    pub(super) fn directory(
        &mut self,
        directory: RootedDirectory,
        name: &[u8],
        depth: usize,
    ) -> Result<(), Problem> {
        self.check_cancelled()?;
        if depth >= MAX_DEPTH {
            return Err(Problem::Limit);
        }
        let metadata = directory.metadata()?;
        if !self.emit(name, depth, Some(&metadata), Some(directory.identity()))? {
            return Ok(());
        }
        self.visit_children(&directory, depth + 1)
    }

    fn visit_children(&mut self, directory: &RootedDirectory, depth: usize) -> Result<(), Problem> {
        let mut scratch = self.memory.reserve(4096)?.bytes(4096)?;
        let scratch: &mut [u8; 4096] = scratch
            .as_mut_slice()
            .try_into()
            .expect("fixed directory scratch");
        let mut failure = None;
        let result = directory.visit_entries(scratch, &mut |name| {
            self.visit_child(directory, name, depth).map_err(|error| {
                failure = Some(error);
                io::ErrorKind::Interrupted.into()
            })
        });
        failure.map_or_else(|| result.map_err(Problem::from), Err)
    }
}
