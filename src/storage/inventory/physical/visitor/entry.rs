use std::fs::{self, Metadata};

use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};

use super::{Entry, Problem, Visitor};

impl Visitor<'_, '_> {
    pub(super) fn emit(
        &mut self,
        name: &[u8],
        depth: usize,
        metadata: Option<&Metadata>,
        identity: Option<FileIdentity>,
    ) -> Result<bool, Problem> {
        // The detailed reference adapter borrows the same physical path.
        (self.emit)(Entry {
            #[cfg(test)]
            path: self.path.path(),
            name,
            depth,
            metadata,
            identity,
        })
    }

    pub(super) fn visit_child(
        &mut self,
        directory: &RootedDirectory,
        name: &[u8],
        depth: usize,
    ) -> Result<(), Problem> {
        self.check_cancelled()?;
        let before = self.path.push(name)?;
        let result = self.open_child(directory, name, depth);
        self.path.len = before;
        result
    }

    fn open_child(
        &mut self,
        directory: &RootedDirectory,
        name: &[u8],
        depth: usize,
    ) -> Result<(), Problem> {
        if let Ok(child) = directory.open_directory_readonly(name) {
            return self.directory(child, name, depth);
        }
        if let Ok(file) = directory.open_readonly_file(name) {
            let metadata = file.metadata()?;
            return self
                .emit(name, depth, Some(&metadata), file_identity(&file).ok())
                .map(|_| ());
        }
        let metadata = fs::symlink_metadata(self.path.path()).ok();
        self.emit(name, depth, metadata.as_ref(), None).map(|_| ())
    }
}
