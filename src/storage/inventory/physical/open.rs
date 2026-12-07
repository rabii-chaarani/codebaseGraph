use std::io;
use std::path::Path;

use crate::storage::locks::{path_identity, RootedDirectory};

pub(in crate::storage::inventory) fn root(path: &Path) -> io::Result<RootedDirectory> {
    path_identity(path)
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))
        .and_then(|identity| RootedDirectory::open_readonly_root(path, identity))
}
