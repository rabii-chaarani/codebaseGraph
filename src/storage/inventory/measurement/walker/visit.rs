use std::io;
use std::path::Path;

use crate::storage::inventory::physical::{self, Problem, MAX_DEPTH};
use crate::storage::locks::RootedDirectory;

use super::{roles::Role, Walker};

mod entry;
mod file;

impl Walker<'_> {
    pub(in crate::storage::inventory::measurement) fn walk(
        &mut self,
        directory: RootedDirectory,
        role: Role,
        path: &Path,
    ) -> io::Result<()> {
        let mut roles = [None; MAX_DEPTH];
        let memory = self.memory.clone();
        let result = physical::rooted(path, directory, &memory, self.cancel, &mut |entry| {
            self.visit_entry(entry, role, &mut roles)
        });
        result.map_err(|problem| {
            self.unknown_sizes = true;
            self.measurement.resource_limited |= matches!(problem, Problem::Limit);
            problem.into()
        })
    }
}
