mod positioned;

use std::fs::File;

/// A bounded positional view of an already-open file. The caller supplies its
/// observed length and retains any file identity or immutability evidence.
pub(in crate::storage::maintenance) struct FileSource<'a> {
    pub(in crate::storage::maintenance) file: &'a File,
    pub(in crate::storage::maintenance) len: u64,
}
