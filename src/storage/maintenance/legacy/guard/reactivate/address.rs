mod parse;

use std::path::Path;

pub(super) struct SourceAddress<'a> {
    pub(super) database: &'a Path,
    pub(super) manifest: &'a Path,
    pub(super) parent: &'a Path,
}
