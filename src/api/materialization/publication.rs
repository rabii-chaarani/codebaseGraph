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

fn publish_direct(
    db_path: PathBuf,
    manifest_path: PathBuf,
    artifact_root: PathBuf,
    mut session: DirectWriteSession,
    workspace: RunWorkspace,
    response: &mut NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    if let Err(error) = workspace.mark_phase(RunPhase::Publishing, None, None) {
        return Err(append_cleanup_error(
            format!("failed to journal direct publication: {error}"),
            workspace
                .abort(Some(error.to_string()))
                .err()
                .map(|cleanup| cleanup.to_string()),
        ));
    }
    if let Err(error) = session.publish() {
        return Err(append_cleanup_error(
            format!("failed to publish direct graph candidate: {error}"),
            workspace
                .abort(Some(error.to_string()))
                .err()
                .map(|cleanup| cleanup.to_string()),
        ));
    }
    if let Err(error) = workspace.mark_phase(RunPhase::Published, None, None) {
        return Err(append_cleanup_error(
            format!("failed to journal completed direct publication: {error}"),
            workspace
                .abort(Some(error.to_string()))
                .err()
                .map(|cleanup| cleanup.to_string()),
        ));
    }
    let published_manifest = match read_manifest(&manifest_path) {
        Ok(manifest) => manifest,
        Err(error) => {
            return Err(append_cleanup_error(
                error.clone(),
                workspace
                    .abort(Some(error))
                    .err()
                    .map(|cleanup| cleanup.to_string()),
            ));
        }
    };
    if let Err(error) = validate_candidate_bundle(
        &db_path,
        &manifest_path,
        &artifact_root,
        &published_manifest,
        response,
    ) {
        return Err(append_cleanup_error(
            error.clone(),
            workspace
                .abort(Some(error))
                .err()
                .map(|cleanup| cleanup.to_string()),
        ));
    }
    defer_artifact_maintenance(response);
    response.storage_format = "direct".to_string();
    response.active_generation = None;
    response.cleanup_pending = false;
    response.pending_runs = 0;
    if let Some(error) = session.take_retirement_issue() {
        response.cleanup_pending = true;
        record_postpublication_cleanup_error(
            response,
            "direct_active_attestation_pending",
            error.to_string(),
        );
    }
    if !manifest_path.exists() {
        return Err(format!(
            "direct manifest publication did not produce {}",
            manifest_path.display()
        ));
    }
    // Publication, its journal transition and required readback have
    // succeeded. Failure to dispose the published run is independent.
    #[cfg(test)]
    POST_DIRECT_CLEANUP_HOOK.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(workspace.root());
        }
    });
    if let Err(error) = workspace.finish() {
        response.cleanup_pending = true;
        response.pending_runs = 1;
        record_postpublication_cleanup_error(
            response,
            "direct_run_cleanup_pending",
            format!("failed to clean direct run workspace: {error}"),
        );
    }
    session.finish();
    Ok(())
}

fn publish_managed(
    artifact_root: PathBuf,
    mut session: ManagedWriteSession,
    store: ManagedStore,
    response: &mut NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    let publication = session
        .publish_with_stats_typed(&response.graph_summary)
        .map_err(|error| format!("failed to publish managed graph generation: {error}"))?;
    let published_generation = publication.generation_id;
    let mut janitor = publication.janitor;
    let read = match store.open_read() {
        Ok(read) => read,
        Err(error) => {
            return Err(append_managed_janitor_secondary(
                format!("failed to reopen managed graph generation: {error}"),
                &mut janitor,
            ))
        }
    };
    if read.generation_id != published_generation {
        let error = format!(
            "managed publish activated {}, but reopened generation was {}",
            published_generation, read.generation_id
        );
        release_managed_validation_snapshot(read, &session, &store, &published_generation);
        return Err(append_managed_janitor_secondary(error, &mut janitor));
    }
    let published_manifest = match read_manifest(&read.manifest_path) {
        Ok(manifest) => manifest,
        Err(error) => {
            release_managed_validation_snapshot(read, &session, &store, &published_generation);
            return Err(append_managed_janitor_secondary(error, &mut janitor));
        }
    };
    if let Err(error) = validate_candidate_bundle(
        &read.db_path,
        &read.manifest_path,
        &artifact_root,
        &published_manifest,
        response,
    ) {
        release_managed_validation_snapshot(read, &session, &store, &published_generation);
        return Err(append_managed_janitor_secondary(error, &mut janitor));
    }
    #[cfg(test)]
    POST_MANAGED_VERIFICATION_HOOK.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(&session, &store);
        }
    });
    let reconciliation = match session.reconcile_typed() {
        Ok(report) => report,
        Err(error) => {
            release_managed_validation_snapshot(read, &session, &store, &published_generation);
            return Err(append_managed_janitor_secondary(
                format!("failed to reconcile managed storage cleanup: {error}"),
                &mut janitor,
            ));
        }
    };
    #[cfg(test)]
    POST_MANAGED_RECONCILE_HOOK.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(&session, &store);
        }
    });
    let recovery_complete = reconciliation.recovery.observation_complete;
    janitor.merge_latest(reconciliation.janitor);
    if let Err(error) = session.check_active_generation(&published_generation) {
        release_managed_validation_snapshot(read, &session, &store, &published_generation);
        return Err(append_managed_janitor_secondary(
            error.to_string(),
            &mut janitor,
        ));
    }
    if recovery_complete {
        let verified = NativeVerifiedGeneration {
            session: &session,
            store: &store,
            read: &read,
            published: &published_generation,
        };
        if let Err(error) =
            crate::storage::maintenance::lifecycle::generations::seal_verified_generation(&verified)
        {
            janitor.record_generation_disposition_failure(error);
        }
    }
    if !recovery_complete {
        janitor.deferred_reason = Some("managed_recovery_deferred");
        janitor.pending = true;
        janitor.observation_complete = false;
    }
    // Release every generation/native-family reader before publishing
    // completion and releasing the writer to the bounded controller.
    release_managed_validation_snapshot(read, &session, &store, &published_generation);
    defer_artifact_maintenance(response);
    response.storage_format = "managed_v2".to_string();
    response.active_generation = Some(published_generation);
    response.cleanup_pending = janitor.pending
        || janitor.legacy.retired_generations_pending > 0
        || janitor.legacy.run_recovery.skipped_locked > 0;
    response.pending_runs = janitor.legacy.run_recovery.skipped_locked;
    record_managed_janitor_report(response, janitor);
    session.finish_without_cleanup();
    Ok(())
}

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
