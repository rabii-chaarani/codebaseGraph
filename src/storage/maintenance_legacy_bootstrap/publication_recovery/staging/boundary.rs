use super::super::gate;
use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlProblem as Problem, FixedControlScratch,
    FixedLockedFile, RootedDirectory,
};
use crate::storage::maintenance_legacy_guard::{invalid, PreparedSourceRecovery};
use std::path::Path;

pub(super) struct Boundary {
    pub(super) gate: FixedLockedFile,
    _staging: RootedDirectory,
    pub(super) root: RootedDirectory,
}

pub(super) fn open(
    (root, staging, gate_path): (&Path, &Path, &Path),
    (staging_id, plan): (FileIdentity, &PreparedSourceRecovery),
    scratch: &mut FixedControlScratch,
) -> Result<Boundary, FixedControlError> {
    let root = RootedDirectory::open_fixed(root, plan.before.binding.root, true, scratch)?;
    let staging = RootedDirectory::open_fixed(staging, staging_id, true, scratch)?;
    if staging.identity() != plan.before.record.member {
        return Err(invalid(Problem::Changed));
    }
    let gate = gate::open(gate_path, scratch)?;
    Ok(Boundary {
        gate,
        _staging: staging,
        root,
    })
}
