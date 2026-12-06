mod lease;
mod payload;

use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::scope_layout::{
    captures::Captured, location::Location, paths::Paths,
};
use crate::storage::maintenance_legacy_guard::PreparedSourceRecovery;

pub(super) struct Boundary {
    _payload: [Option<FixedLockedFile>; 3],
    pub(super) gate: FixedLockedFile,
    _writer: FixedLockedFile,
    pub(super) root: RootedDirectory,
}

pub(super) fn open(
    location: &Location,
    paths: &Paths,
    captured: &mut Captured,
    plan: &PreparedSourceRecovery,
    grant: &mut MutationGrant,
) -> Result<Boundary, FixedControlError> {
    let (root, writer, gate) =
        lease::open(location, paths, captured, plan.before.binding.root, grant)?;
    let payload = payload::lock(paths, plan.after.phase, &mut captured.scratch)?;
    Ok(Boundary {
        _payload: payload,
        gate,
        _writer: writer,
        root,
    })
}
