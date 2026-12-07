use std::fs::{self, Metadata};
use std::path::Path;

use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::{leaf, root, rooted, Entry, Problem};

pub(in crate::storage::inventory) fn path(
    path: &Path,
    memory: &CleanupMemory,
    emit: &mut dyn FnMut(Entry<'_>) -> Result<bool, Problem>,
) -> Result<(), Problem> {
    let metadata = fs::symlink_metadata(path).ok();
    if !super::super::real_path(path)
        || metadata
            .as_ref()
            .is_none_or(|m| !m.is_dir() && !m.is_file())
    {
        return emit(Entry {
            #[cfg(test)]
            path,
            name: b"",
            depth: 0,
            metadata: metadata.as_ref(),
            identity: None,
        })
        .map(|_| ());
    }
    if metadata.as_ref().is_some_and(Metadata::is_dir) {
        return rooted(path, root(path)?, memory, &|| false, emit);
    }
    leaf::visit(path, metadata, emit)
}
