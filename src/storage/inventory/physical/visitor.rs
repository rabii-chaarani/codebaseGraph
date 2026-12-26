//! The visitor holds one charged name buffer for the whole traversal.
//! Recursion keeps rooted directory handles and per-depth iteration scratch.
//! A callback can stop descent while still observing the current entry.

use std::path::Path;

use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::{Entry, Problem};

mod buffer;
mod directory;
mod entry;

use buffer::PathBuffer;

struct Visitor<'a, 'b> {
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
    path: PathBuffer,
    emit: &'b mut dyn FnMut(Entry<'_>) -> Result<bool, Problem>,
}

pub(in crate::storage::inventory) fn rooted(
    path: &Path,
    directory: RootedDirectory,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    emit: &mut dyn FnMut(Entry<'_>) -> Result<bool, Problem>,
) -> Result<(), Problem> {
    Visitor {
        memory,
        cancel,
        path: PathBuffer::new(path, memory)?,
        emit,
    }
    .directory(directory, b"", 0)
}

impl Visitor<'_, '_> {
    fn check_cancelled(&self) -> Result<(), Problem> {
        // Observe cancellation before allocating scratch or opening a child.
        if (self.cancel)() {
            return Err(Problem::Cancelled);
        }
        Ok(())
    }
}
