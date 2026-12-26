pub(super) mod positional;
mod read;

use std::fs::File;

/// Keep the JSON scan at its own offset. On Windows, reading a value by
/// position moves the file cursor, including the cursor shared by a clone.
pub(super) struct Input<'a> {
    file: &'a File,
    offset: u64,
}

impl<'a> Input<'a> {
    pub(super) fn new(file: &'a File) -> Self {
        Self { file, offset: 0 }
    }
}
