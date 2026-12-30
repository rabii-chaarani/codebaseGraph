//! Stable parent controls and replay for closed workspace removal.

mod advance;
mod begin;
mod bootstrap;
mod directory;
mod errors;
mod names;
mod outcome;
mod parent_controls;
mod pending;
mod prepare;
mod prepared;
mod read;
mod record;
mod transport;

pub(crate) use advance::advance_workspace_root_removal;
pub(crate) use begin::begin_workspace_root_removal;
pub(crate) use bootstrap::initialize_fresh_workspace_gate;
pub(crate) use outcome::WorkspaceRemovalProgress;
#[cfg(test)]
pub(crate) use outcome::WorkspaceRootOutcome;
pub(crate) use pending::finish_prior_removal;
#[cfg(test)]
pub(crate) use pending::prepare_pending_workspace_root_removal;
pub(crate) use pending::prepare_pending_workspace_root_removal_for_target;
#[cfg(test)]
pub(crate) use prepare::prepare_workspace_root_removal;
pub(crate) use prepare::prepare_workspace_root_removal_boxed;
pub(crate) use prepared::PreparedWorkspaceRemoval;
pub(in crate::storage) use record::legacy_bootstrap_idle_image;

#[cfg(test)]
#[path = "workspace_gate/tests/preparation_layout_tests.rs"]
mod preparation_layout_tests;
