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
    let request_db_path = execution.request_db_path();
    let request_manifest_path = execution.request_manifest_path();
    let artifact_root = execution.artifact_root().to_path_buf();
    let manifest = match write_manifest(
        &request_manifest_path,
        request,
        &response.materialized_entries,
        response.graph_build_digest.clone(),
        response.search_backend.clone(),
    ) {
        Ok(manifest) => manifest,
        Err(error) => return Err(execution.abort_with_cleanup(error)),
    };
    if let Err(error) = validate_candidate_bundle(
        &request_db_path,
        &request_manifest_path,
        &artifact_root,
        &manifest,
        response,
    ) {
        return Err(execution.abort_with_cleanup(error));
    }

    if let Some(identity) = identity {
        if let Err(error) = identity.validate() {
            return Err(execution.abort_with_cleanup(format!(
                "materialization repository identity changed before publication: {error}"
            )));
        }
    }

    match execution {
        StorageExecution::Direct {
            db_path,
            manifest_path,
            artifact_root,
            session,
            workspace,
            ..
        } => publish_direct(
            db_path,
            manifest_path,
            artifact_root,
            session,
            workspace,
            response,
        ),
        StorageExecution::Managed {
            artifact_root,
            session,
            store,
            ..
        } => publish_managed(artifact_root, session, store, response),
    }
}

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
fn release_managed_validation_snapshot(
    read: ManagedReadSnapshot,
    session: &ManagedWriteSession,
    store: &ManagedStore,
    generation: &str,
) {
    drop(read);
    #[cfg(test)]
    POST_MANAGED_SNAPSHOT_DROP_HOOK.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(session, store, generation);
        }
    });
    #[cfg(not(test))]
    let _ = (session, store, generation);
}

/// Only this module constructs this token, after actual native readback and
/// required reconciliation/current-identity checks. Its borrows retain the
/// genuine publishing session writer and the verified generation reader.
pub(crate) struct NativeVerifiedGeneration<'a> {
    session: &'a ManagedWriteSession,
    store: &'a ManagedStore,
    read: &'a ManagedReadSnapshot,
    published: &'a str,
}
impl NativeVerifiedGeneration<'_> {
    pub(crate) fn layout(&self) -> &ManagedLayout {
        self.store.layout()
    }
    pub(crate) fn writer(&self) -> &crate::storage::locks::WriterLease {
        self.session
            .writer_lease()
            .expect("verified publication retains its actual writer")
    }
    pub(crate) fn generation_id(&self) -> &str {
        debug_assert_eq!(self.read.generation_id, self.published);
        self.published
    }
    pub(crate) fn previous_generation_id(&self) -> Option<&str> {
        self.session
            .base_generation
            .as_ref()
            .map(|generation| generation.generation_id.as_str())
    }
}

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
