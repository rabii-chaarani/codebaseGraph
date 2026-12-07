mod open;
mod read;
#[cfg(windows)]
mod windows;

use std::fs::File;

/// Positional reads do not disturb the scanner's read-ahead/cursor. Duplicated
/// Unix FDs would share offsets, so File::try_clone is deliberately not used.
pub(in crate::storage::maintenance::inspection::projection) struct SpanReader<'a> {
    file: &'a File,
    #[cfg(windows)]
    independent: File,
    pub(in crate::storage::maintenance::inspection::projection) offset: u64,
    end: u64,
}
