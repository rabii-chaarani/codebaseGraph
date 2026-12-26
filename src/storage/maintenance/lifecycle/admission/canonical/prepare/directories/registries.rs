use crate::storage::maintenance::lifecycle::admission::{
    invalid, AdmissionError, Entry, FixedControlScratch, Kind, Problem,
};

use super::WorkspacePaths;

pub(in super::super) struct Registries {
    pub(in super::super) workers: Entry,
    pub(in super::super) phases: Entry,
    pub(in super::super) worker_state: Entry,
    pub(in super::super) direct: bool,
}

pub(super) fn capture(
    paths: WorkspacePaths,
    scratch: &mut FixedControlScratch,
) -> Result<Registries, AdmissionError> {
    let workers = Entry::prepare(paths.workers, Kind::Directory, true, scratch)?;
    let phases = Entry::prepare(paths.phases, Kind::Directory, true, scratch)?;
    let worker_state = Entry::prepare(paths.state, Kind::File, true, scratch)?;
    // A live descriptor needs its own bounded process proof before work can proceed.
    if worker_state.stamp.is_some() {
        return Err(invalid(Problem::Busy));
    }
    Ok(Registries {
        workers,
        phases,
        worker_state,
        direct: paths.direct,
    })
}
