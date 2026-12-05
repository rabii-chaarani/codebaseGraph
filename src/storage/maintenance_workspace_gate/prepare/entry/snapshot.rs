use std::path::Path;

use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_controls::PreparedTerminalWorkspace;
use crate::storage::maintenance_ownership::ReferenceDomain;

use super::super::result::PreparedRemoval;
use super::super::{assemble, inspect, site};
use super::authority;

pub(super) fn prepare(
    root: &Path,
    domain: &ReferenceDomain,
    terminal: Option<&PreparedTerminalWorkspace>,
    memory: &CleanupMemory,
) -> PreparedRemoval {
    let mut prepared = authority::observe(root, domain, memory)?;
    let site = site::observe(root)?;
    let mut intent = prepared.intent(root, &site, terminal)?;
    let observed = inspect::observe(&site, &mut intent, &mut prepared.budget.visit)?;
    assemble::seal(
        assemble::Assembly {
            root,
            budget: prepared.budget,
            authority: prepared.authority,
            site,
            intent,
            observed,
        },
        memory,
    )
}
