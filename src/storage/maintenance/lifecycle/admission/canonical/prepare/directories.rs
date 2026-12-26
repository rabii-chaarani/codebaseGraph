use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, Entry, FixedControlScratch, Kind, MaintenanceTarget, Path,
};

use super::layout::WorkspacePaths;

mod registries;

pub(super) struct Directories {
    pub(super) root: Entry,
    pub(super) repository: Entry,
    pub(super) state: Entry,
    pub(super) registries: registries::Registries,
}

pub(super) fn destination(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<Entry, AdmissionError> {
    Entry::prepare(path.to_owned(), Kind::Directory, false, scratch)
}

pub(super) fn capture(
    target: &MaintenanceTarget,
    root: &Path,
    workspaces: WorkspacePaths,
    scratch: &mut FixedControlScratch,
) -> Result<Directories, AdmissionError> {
    let root = destination(root, scratch)?;
    let repository = destination(&target.repository_root, scratch)?;
    let state = destination(&target.state_root, scratch)?;
    let registries = registries::capture(workspaces, scratch)?;
    Ok(Directories {
        root,
        repository,
        state,
        registries,
    })
}
