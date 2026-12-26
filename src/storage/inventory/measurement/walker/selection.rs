use std::path::Path;

use crate::storage::inventory::MaintenanceTarget;

mod active;
mod names;

pub(super) use names::LocalNames;

use active::ActiveName;

pub(in crate::storage::inventory::measurement) struct Selection<'a> {
    pub(in crate::storage::inventory::measurement) active: ActiveName,
    pub(super) names: LocalNames<'a>,
}

pub(super) fn from_target<'a>(
    target: &'a MaintenanceTarget,
    artifacts: Option<&'a Path>,
) -> Selection<'a> {
    Selection {
        active: ActiveName::default(),
        names: names::local_names(target, artifacts),
    }
}
