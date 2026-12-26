mod entry;

use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedControlScratch, FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;
use std::path::Path;

pub(super) fn owner_name(path: &Path) -> Result<&[u8], FixedControlError> {
    path.file_name()
        .map(|name| name.as_encoded_bytes())
        .ok_or_else(|| invalid(Problem::InvalidRecord))
}

pub(super) fn directory(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<Option<(RootedDirectory, File)>, FixedControlError> {
    let Some(file) = entry::open(path, Kind::Directory, scratch)? else {
        return Ok(None);
    };
    let identity = FixedFileStamp::capture(&file, Kind::Directory)?.identity();
    let root = RootedDirectory::open_fixed(path, identity, false, scratch)?;
    Ok(Some((root, file)))
}

pub(super) fn file(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<Option<File>, FixedControlError> {
    entry::open(path, Kind::File, scratch)
}
