use super::super::super::{checked_entry, PreparedLegacyScope};
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use std::path::Path;

pub(super) struct Directories {
    pub(super) member: RootedDirectory,
    pub(super) artifact: RootedDirectory,
    pub(super) root: RootedDirectory,
    _member_file: File,
    _artifact_file: File,
    _root_file: File,
}

pub(super) fn open(
    prepared: &mut PreparedLegacyScope,
    grant: &mut MutationGrant,
) -> Result<Directories, FixedControlError> {
    let location = &prepared.location;
    let entries = &prepared.captured.entries;
    let scratch = &mut prepared.captured.scratch;
    let root_file = checked_entry(&location.root, entries[0], scratch, grant)?;
    let artifact_file = checked_entry(&location.artifact, entries[2], scratch, grant)?;
    let member_file = checked_entry(&location.member, entries[3], scratch, grant)?;
    let root = from_pin(&location.root, &root_file)?;
    let artifact = from_pin(&location.artifact, &artifact_file)?;
    let member = from_pin(&location.member, &member_file)?;
    Ok(Directories {
        member,
        artifact,
        root,
        _member_file: member_file,
        _artifact_file: artifact_file,
        _root_file: root_file,
    })
}

fn from_pin(path: &Path, pin: &File) -> Result<RootedDirectory, FixedControlError> {
    RootedDirectory::open(
        path,
        FixedFileStamp::capture(pin, Kind::Directory)?.identity(),
    )
    .map_err(FixedControlError::from)
}
