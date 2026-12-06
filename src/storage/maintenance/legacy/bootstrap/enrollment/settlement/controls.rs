use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::legacy::bootstrap::enrollment::custody::Custody;
use std::fs::File;

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) struct SourceControls<'a> {
    pub(super) root: &'a RootedDirectory,
    pub(super) gate: &'a File,
    pub(super) state: &'a File,
    pub(super) owner: &'a File,
    pub(super) repository: &'a File,
    pub(super) created: bool,
    pub(super) artifact: FileIdentity,
    pub(super) member: FileIdentity,
}

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) fn borrow(
    custody: &Custody,
) -> SourceControls<'_> {
    let directories = &custody.directories;
    SourceControls {
        root: &directories.root,
        gate: custody.write.gate.file(),
        state: &custody.state.file,
        owner: custody.write.owner.file(),
        repository: &directories.pins.repository,
        created: custody.state.created,
        artifact: directories.artifact.identity(),
        member: directories.member.identity(),
    }
}
