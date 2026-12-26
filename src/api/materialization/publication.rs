use super::manifest::{read_manifest, write_manifest};
use super::report::{
    append_cleanup_error, append_managed_janitor_secondary, defer_artifact_maintenance,
    record_managed_janitor_report, record_postpublication_cleanup_error,
};
use super::storage::StorageExecution;
use super::validation::validate_candidate_bundle;
use crate::api::context::RepositoryIdentity;
use crate::protocol::{NativeSyntaxMaterializationRequest, NativeSyntaxMaterializationResponse};
use crate::storage::direct::DirectWriteSession;
use crate::storage::layout::managed::ManagedLayout;
use crate::storage::managed::{ManagedReadSnapshot, ManagedStore, ManagedWriteSession};
use crate::storage::run_workspace::{RunPhase, RunWorkspace};
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;

pub(super) fn finalize_materialization(
    execution: StorageExecution,
    request: &NativeSyntaxMaterializationRequest,
    response: &mut NativeSyntaxMaterializationResponse,
    identity: Option<&RepositoryIdentity>,
) -> Result<(), String> {
    // Finalization occurs after the public pipeline's guard is released.
    // The execution/session and scoped run remain active through all effects.
    let _reference_mutation =
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_existing(
            execution.artifact_root(),
        )
        .map_err(|error| error.to_string())?;
    if let Err(error) = preflight::validate(&execution, request, response, identity) {
        return Err(execution.abort_with_cleanup(error));
    }
    dispatch::publish(execution, response)
}
mod dispatch;
mod preflight;
mod snapshot;
use snapshot::release_managed_validation_snapshot;
mod verified;
pub(crate) use verified::NativeVerifiedGeneration;
mod direct;
use direct::publish_direct;
mod completion;
mod journal;
mod managed;
mod readback;
mod reconcile;
mod seal;
mod status;
use crate::storage::managed::ManagedJanitorReport;
use managed::publish_managed;
#[cfg(test)]
pub(super) type ManagedTestHook = fn(&ManagedWriteSession, &ManagedStore);
#[cfg(test)]
pub(super) type ManagedSnapshotTestHook = fn(&ManagedWriteSession, &ManagedStore, &str);

#[cfg(test)]
thread_local! {
    // Inject a real workspace cleanup failure only after commit/readback.
    pub(super) static POST_DIRECT_CLEANUP_HOOK: std::cell::Cell<Option<fn(&Path)>> = const { std::cell::Cell::new(None) };
    static POST_MANAGED_VERIFICATION_HOOK: std::cell::Cell<Option<ManagedTestHook>> = const { std::cell::Cell::new(None) };
    pub(super) static POST_MANAGED_RECONCILE_HOOK: std::cell::Cell<Option<ManagedTestHook>> = const { std::cell::Cell::new(None) };
    pub(super) static POST_MANAGED_SNAPSHOT_DROP_HOOK: std::cell::Cell<Option<ManagedSnapshotTestHook>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
mod tests;
