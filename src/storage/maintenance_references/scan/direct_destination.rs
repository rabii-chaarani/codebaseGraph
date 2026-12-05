mod current;
mod sidecars;

use super::{ArtifactReferences, Inputs, ReferenceIssue};
use crate::storage::{
    inventory::{default_direct, MaintenanceTarget},
    locks::FixedControlScratch,
    maintenance_ownership::ReferenceDomain,
};
use std::path::PathBuf;

pub(super) fn scan(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    scratch: &mut FixedControlScratch,
    inputs: &mut Inputs<'_, '_>,
    result: &mut ArtifactReferences,
) -> Result<(), ReferenceIssue> {
    let pair = target
        .direct_pair
        .clone()
        .unwrap_or_else(|| default_direct(target));
    let layout = crate::storage::layout::direct::DirectLayout::new(&pair.database, &pair.manifest);
    if layout.artifact_root_path() != domain.artifact_root() {
        return Err(ReferenceIssue::Unknown);
    }
    // Recovery, candidate, and shadow manifests can refer to keys absent from current.
    let mut shadow = pair.manifest.as_os_str().to_os_string();
    shadow.push(".shadow");
    let evidence = [
        layout.journal_path(),
        layout.manifest_candidate_path(),
        PathBuf::from(shadow),
    ];
    sidecars::scan(&evidence, scratch, result)?;
    current::scan(&pair.manifest, scratch, inputs, result)
}
