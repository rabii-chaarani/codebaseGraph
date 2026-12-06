use super::{legacy, DirectLayout};
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use std::{io, path::Path};

pub(super) fn matches(
    root: &RootedDirectory,
    layout: &DirectLayout,
    observed: &legacy::Observation,
) -> bool {
    file_matches(root, layout.db_path(), observed.record.database)
        && file_matches(root, layout.manifest_path(), observed.record.manifest)
}

fn file_matches(root: &RootedDirectory, path: &Path, expected: Option<FixedFileStamp>) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    match root.open_readonly_file(name.as_encoded_bytes()) {
        Ok(file) => expected.is_some_and(|stamp| stamp.recheck(&file).is_ok()),
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}
