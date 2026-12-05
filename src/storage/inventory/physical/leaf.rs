use std::fs::Metadata;
use std::io;
use std::path::Path;

use crate::storage::locks::{file_identity, path_identity, FileIdentity};

use super::{root, Entry, Problem};

pub(super) fn visit(
    path: &Path,
    metadata: Option<Metadata>,
    emit: &mut dyn FnMut(Entry<'_>) -> Result<bool, Problem>,
) -> Result<(), Problem> {
    let (identity, actual) = opened(path)
        .map(|(identity, metadata)| (Some(identity), Some(metadata)))
        .unwrap_or((None, metadata));
    emit(Entry {
        #[cfg(test)]
        path,
        name: path
            .file_name()
            .map_or(b"".as_slice(), |name| name.as_encoded_bytes()),
        depth: 0,
        metadata: actual.as_ref(),
        identity,
    })?;
    match identity {
        Some(identity) if path_identity(path).ok() != Some(identity) => {
            Err(Problem::Io(io::ErrorKind::InvalidData))
        }
        _ => Ok(()),
    }
}

fn opened(path: &Path) -> Option<(FileIdentity, Metadata)> {
    let parent = path.parent()?;
    let root = root(parent).ok()?;
    let file = root
        .open_readonly_file(path.file_name()?.as_encoded_bytes())
        .ok()?;
    Some((file_identity(&file).ok()?, file.metadata().ok()?))
}
