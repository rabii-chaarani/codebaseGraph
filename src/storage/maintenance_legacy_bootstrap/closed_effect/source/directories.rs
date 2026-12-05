use super::super::super::{checked_entry, PreparedLegacyScope};
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance_budget::MutationGrant;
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
    let scratch = &mut prepared.scratch;
    let root_file = checked_entry(&prepared.root, prepared.entries[0], scratch, grant)?;
    let artifact_file = checked_entry(&prepared.artifact, prepared.entries[2], scratch, grant)?;
    let member_file = checked_entry(&prepared.member, prepared.entries[3], scratch, grant)?;
    let root = from_pin(&prepared.root, &root_file)?;
    let artifact = from_pin(&prepared.artifact, &artifact_file)?;
    let member = from_pin(&prepared.member, &member_file)?;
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
