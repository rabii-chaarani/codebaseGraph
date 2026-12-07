use super::DirectoryObservation;
use crate::storage::locks::{
    open_fixed_control, FixedControlKind, FixedControlScratch, FixedFileStamp, RootedDirectory,
};
use std::path::{Path, PathBuf};
use {
    crate::storage::maintenance::collection::references::scan::control,
    crate::storage::maintenance::collection::references::ReferenceIssue,
};

impl DirectoryObservation {
    pub(in crate::storage::maintenance::collection::references::scan) fn new(
        path: PathBuf,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, ReferenceIssue> {
        let file = open_fixed_control(&path, FixedControlKind::Directory, false, scratch)
            .map_err(control)?;
        let stamp = FixedFileStamp::capture(&file, FixedControlKind::Directory).map_err(control)?;
        Ok(Self { path, file, stamp })
    }

    pub(in crate::storage::maintenance::collection::references::scan) fn anchor(
        &self,
        scratch: &mut FixedControlScratch,
    ) -> Result<RootedDirectory, ReferenceIssue> {
        open_anchor(&self.path, scratch)
    }

    pub(in crate::storage::maintenance::collection::references::scan) fn recheck(
        &self,
        scratch: &mut FixedControlScratch,
    ) -> Result<(), ReferenceIssue> {
        self.stamp.recheck(&self.file).map_err(control)?;
        let current = open_fixed_control(&self.path, FixedControlKind::Directory, false, scratch)
            .map_err(control)?;
        self.stamp.recheck(&current).map_err(control)
    }
}

fn open_anchor(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<RootedDirectory, ReferenceIssue> {
    let file =
        open_fixed_control(path, FixedControlKind::Directory, false, scratch).map_err(control)?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::Directory).map_err(control)?;
    RootedDirectory::open_fixed(path, stamp.identity(), false, scratch).map_err(control)
}
