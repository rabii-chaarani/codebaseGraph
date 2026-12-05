use super::generation::{
    validate_candidate_generation, validate_ready_generation, write_generation_metadata_with_stats,
    ActiveGeneration,
};
#[cfg(test)]
use super::reports::{ManagedCleanupReport, ManagedJanitorReport};
use super::reports::{ManagedJanitorStage, ManagedPublication, ManagedReconciliation};
use super::ManagedStore;
use crate::error::NativeError;
use crate::storage::atomic::{create_new_file, sync_dir};
use crate::storage::containment::{collect_registry, ensure_registry_empty};
use crate::storage::layout::{
    generation::managed_generation_id, generation::CandidateGenerationLayout,
    generation::GenerationPaths, root::create_fresh_reference_root,
};
use crate::storage::locks::WriterLease;
use crate::storage::maintenance_ownership::{
    initialize_fresh_reference_domain, ArtifactUseLease, ReferenceDomain,
};
use crate::storage::run_workspace::{ParentRunScope, RunPhase, RunWorkspace};
use std::io::Write;
use std::path::PathBuf;

pub(crate) trait GenerationStats {
    fn node_count(&self) -> usize;
    fn edge_count(&self) -> usize;
}

impl GenerationStats for crate::protocol::GraphSummary {
    fn node_count(&self) -> usize {
        self.node_count
    }

    fn edge_count(&self) -> usize {
        self.edge_count
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ManagedCandidate {
    pub generation_id: String,
    pub paths: GenerationPaths,
}

impl ManagedCandidate {
    pub(crate) fn paths(&self) -> &GenerationPaths {
        &self.paths
    }
}

#[derive(Debug)]
pub(crate) struct ManagedWriteSession {
    store: ManagedStore,
    workspace: Option<RunWorkspace>,
    writer_lease: Option<WriterLease>,
    pub candidate: ManagedCandidate,
    pub base_generation: Option<ActiveGeneration>,
    ready: bool,
    finished: bool,
    #[cfg(test)]
    publication_report: Option<ManagedJanitorReport>,
}

impl ManagedWriteSession {
    pub(crate) fn writer_lease(&self) -> Result<&WriterLease, NativeError> {
        self.writer_lease
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("write session is finished".into()))
    }

    pub(crate) fn phase_workspace_root(&self) -> PathBuf {
        self.store.layout.phase_workspace_root()
    }
    pub(crate) fn staging_root(&self) -> Option<PathBuf> {
        self.workspace.as_ref().map(RunWorkspace::staging_root)
    }

    pub(crate) fn candidate_db_path(&self) -> PathBuf {
        self.candidate.paths.db_path()
    }

    pub(crate) fn candidate_manifest_path(&self) -> PathBuf {
        self.candidate.paths.manifest_path()
    }

    pub(crate) fn base_manifest_path(&self) -> Result<Option<PathBuf>, NativeError> {
        self.base_generation
            .as_ref()
            .map(|generation| {
                self.store
                    .layout
                    .generation(&generation.generation_id)
                    .map(|paths| paths.manifest_path())
            })
            .transpose()
    }

    pub(crate) fn mark_ready_with_stats<S: GenerationStats>(
        &mut self,
        graph_summary: &S,
    ) -> Result<(), NativeError> {
        self.store.prepare_candidate(
            self.workspace.as_ref().ok_or_else(|| {
                NativeError::InvalidInput("managed write session already finished".to_string())
            })?,
            &self.candidate,
            graph_summary,
        )?;
        self.ready = true;
        Ok(())
    }

    pub(crate) fn abort(mut self, error: Option<String>) -> Result<(), NativeError> {
        self.finished = true;
        let result = match self.workspace.take() {
            Some(workspace) => workspace.abort(error),
            None => Ok(()),
        };
        drop(self.writer_lease.take());
        result
    }

    #[cfg(test)]
    pub(crate) fn publish_with_stats<S: GenerationStats>(
        &mut self,
        graph_summary: &S,
    ) -> Result<String, NativeError> {
        let mut publication = self.publish_with_stats_typed(graph_summary)?;
        // Explicit historical adapter only: production publication waits for
        // native verification before genuine generation disposition is sealed.
        if let Err(error) = self.store.finalize_previous_retirement(
            self.base_generation
                .as_ref()
                .map(|active| active.generation_id.as_str()),
        ) {
            publication
                .janitor
                .issue(ManagedJanitorStage::PreviousRetirementMarker, error, true);
        }
        self.publication_report = Some(publication.janitor);
        Ok(publication.generation_id)
    }

    pub(crate) fn publish_with_stats_typed<S: GenerationStats>(
        &mut self,
        graph_summary: &S,
    ) -> Result<ManagedPublication, NativeError> {
        if !self.ready {
            if let Err(error) = self.mark_ready_with_stats(graph_summary) {
                return Err(self.abort_after_error(error));
            }
        }
        let workspace = self.take_workspace()?;
        if let Err(error) = workspace.mark_phase(RunPhase::Publishing, None, None) {
            self.finished = true;
            let error = abort_workspace_after_error(workspace, error);
            drop(self.writer_lease.take());
            return Err(error);
        }
        let mut janitor = match self
            .store
            .publish_candidate_inner_typed(&workspace, &self.candidate.generation_id)
        {
            Ok(report) => report,
            Err(failure) => {
                self.finished = true;
                let error = if failure.may_have_effects {
                    workspace.retain_for_recovery();
                    failure.source
                } else {
                    abort_workspace_after_error(workspace, failure.source)
                };
                drop(self.writer_lease.take());
                return Err(error);
            }
        };
        let generation_id = self.candidate.generation_id.clone();
        if self.base_generation.is_some() {
            janitor.pending = true;
            janitor.legacy.retired_pending = 1;
            janitor.legacy.retired_generations_pending = 1;
            janitor.deferred_reason = Some("managed_generation_collection_deferred");
        }
        #[cfg(test)]
        super::faults::run_post_publication_hook(workspace.root());
        // These are the same resolved publication's independent optional
        // finalization steps. A failed journal update does not invent an extant
        // run if actual disposal subsequently succeeds.
        if let Err(error) =
            workspace.mark_phase(RunPhase::Published, Some(generation_id.clone()), None)
        {
            janitor.issue(ManagedJanitorStage::PublishedRunJournal, error, false);
        }
        if let Err(error) = workspace.finish() {
            janitor.issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
            janitor.legacy.run_recovery.skipped_locked = 1;
        }
        Ok(ManagedPublication {
            generation_id,
            janitor,
        })
    }

    pub(crate) fn phase_owner_scope(&self) -> Option<ParentRunScope> {
        self.workspace.as_ref()?.phase_owner_scope()
    }

    pub(crate) fn reconcile_typed(&self) -> Result<ManagedReconciliation, NativeError> {
        let writer = self.writer_lease()?;
        self.store.recover_required_with_owned_writer(writer)
    }
    #[cfg(test)]
    pub(crate) fn recover_and_gc(&self) -> Result<ManagedCleanupReport, NativeError> {
        self.store
            .cleanup_with_owned_writer_typed(self.writer_lease()?)?
            .janitor
            .into_legacy()
    }
    pub(crate) fn check_active_generation(&self, expected: &str) -> Result<(), NativeError> {
        let active = self.store.read_active_with_shared_lock()?;
        if active.as_ref().map(|a| a.generation_id.as_str()) != Some(expected) {
            return Err(NativeError::InvalidInput(format!(
                "managed publish activated {}, but reopened generation was {:?}",
                expected,
                active.map(|a| a.generation_id)
            )));
        }
        validate_ready_generation(&self.store.layout.generation(expected)?)
    }
    pub(crate) fn finish_without_cleanup(mut self) {
        self.finished = true;
        drop(self.writer_lease.take());
    }

    #[cfg(test)]
    pub(crate) fn finish(mut self) {
        let _legacy_report = self.publication_report.take();
        self.finished = true;
        drop(self.writer_lease.take());
        // A final old-generation reader may have released its lease while this
        // writer still held publication ownership. Retry once after releasing it.
        let _ = self.store.cleanup();
    }

    fn abort_after_error(&mut self, error: NativeError) -> NativeError {
        self.finished = true;
        let error = match self.workspace.take() {
            Some(workspace) => abort_workspace_after_error(workspace, error),
            None => error,
        };
        drop(self.writer_lease.take());
        error
    }

    #[cfg(test)]
    pub(super) fn workspace_root(&self) -> &std::path::Path {
        self.workspace.as_ref().unwrap().root()
    }

    pub(super) fn take_workspace(&mut self) -> Result<RunWorkspace, NativeError> {
        self.workspace.take().ok_or_else(|| {
            NativeError::InvalidInput("managed write session has already been finished".to_string())
        })
    }
}

impl Drop for ManagedWriteSession {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        if let Some(workspace) = self.workspace.take() {
            let _ = workspace.abort(Some(
                "managed write session dropped without publish".to_string(),
            ));
        }
    }
}

impl ManagedStore {
    pub(crate) fn begin_write(&self) -> Result<ManagedWriteSession, NativeError> {
        let fresh = create_fresh_reference_root(self.layout.storage_root())?;
        self.ensure_layout()?;
        let mut writer_lease = self.open_writer_lock()?;
        let reference_domain = ReferenceDomain::managed(&self.layout)?;
        if let Some(fresh) = &fresh {
            initialize_fresh_reference_domain(&reference_domain, fresh, &writer_lease)?;
        }
        // Legacy roots may acquire their first ordinary use lock here. Observe
        // the real scope again after that producer-only coordination step, so
        // upgraded run associations never retain a stale missing-lock stamp.
        let mut artifact_use = ArtifactUseLease::acquire_shared(&self.layout.artifacts_root())?;
        let reference_domain = ReferenceDomain::managed(&self.layout)?;
        artifact_use.bind_reference_domain(&reference_domain)?;
        writer_lease.retain(artifact_use.into_lock());
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(NativeError::InvalidInput)?;
        collect_registry(&self.layout.phase_workspace_root()).map_err(NativeError::InvalidInput)?;
        let base_generation = self.read_active_with_shared_lock()?;
        let mut workspace = RunWorkspace::create_scoped(
            self.layout.runs_root(),
            &reference_domain,
            base_generation
                .as_ref()
                .map(|value| value.generation_id.clone()),
        )?;

        workspace.set_cleanup_barrier(self.layout.phase_workspace_root())?;
        let generation_id = managed_generation_id();
        let candidate_layout =
            CandidateGenerationLayout::new(workspace.candidate_root(), generation_id.clone());
        let paths = candidate_layout.generation_paths();
        paths.ensure_root()?;
        workspace.register_candidate(generation_id.clone())?;

        Ok(ManagedWriteSession {
            store: self.clone(),
            workspace: Some(workspace),
            writer_lease: Some(writer_lease),
            candidate: ManagedCandidate {
                generation_id,
                paths,
            },
            base_generation,
            ready: false,
            finished: false,
            #[cfg(test)]
            publication_report: None,
        })
    }

    fn prepare_candidate<S: GenerationStats>(
        &self,
        workspace: &RunWorkspace,
        candidate: &ManagedCandidate,
        graph_summary: &S,
    ) -> Result<(), NativeError> {
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(NativeError::InvalidInput)?;
        validate_candidate_generation(&candidate.paths)?;
        write_generation_metadata_with_stats(
            &candidate.paths,
            workspace.journal()?.base_generation_id,
            graph_summary.node_count(),
            graph_summary.edge_count(),
        )?;
        let mut ready = create_new_file(&candidate.paths.ready_path())?;
        ready.write_all(b"prepared\n")?;
        ready.sync_all()?;
        sync_dir(candidate.paths.root())?;
        workspace.mark_candidate_ready()
    }
}

fn abort_workspace_after_error(workspace: RunWorkspace, primary: NativeError) -> NativeError {
    match workspace.abort(Some(primary.to_string())) {
        Ok(()) => primary,
        Err(cleanup) => NativeError::InvalidInput(format!("{primary}; cleanup failed: {cleanup}")),
    }
}
