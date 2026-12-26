use std::fs;
use std::io;
use std::path::Path;

use crate::storage::inventory::physical;

use super::super::super::statistics::ACTIVE_GRAPH;
use super::Walker;

impl Walker<'_> {
    pub(in crate::storage::inventory::measurement) fn file(
        &mut self,
        path: &Path,
    ) -> io::Result<()> {
        match fs::symlink_metadata(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
            Ok(_) => {}
        }
        let memory = self.memory.clone();
        physical::path(path, &memory, &mut |entry| {
            match (entry.metadata, entry.identity) {
                (Some(metadata), Some(identity)) if metadata.is_file() => {
                    if self.remember(identity) {
                        self.measurement.account(metadata, ACTIVE_GRAPH, 0);
                    }
                }
                _ => self.mark_unmeasurable(),
            }
            Ok(false)
        })
        .map_err(Into::into)
    }
}
