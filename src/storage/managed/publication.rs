use super::generation::{
    read_generation_metadata, unix_time_ms, validate_ready_generation, ActiveGeneration,
    ManagedValidationError, MANAGED_SCHEMA_VERSION,
};
use super::reports::ManagedJanitorReport;
use super::ManagedStore;
use crate::error::NativeError;
use crate::storage::atomic::{sync_dir, write_json_atomically};
use crate::storage::containment::ensure_registry_empty;
use crate::storage::layout::{
    generation::validate_generation_id, generation::CandidateGenerationLayout,
    generation::GenerationPaths,
};
use crate::storage::locks::LockMode;
use crate::storage::run_workspace::{RunJournal, RunWorkspace};
use std::fs;
use std::path::Path;

#[derive(Debug)]
pub(super) struct PublicationFailure {
    pub(super) source: NativeError,
    pub(super) may_have_effects: bool,
}
impl PublicationFailure {
    fn before(source: NativeError) -> Self {
        Self {
            source,
            may_have_effects: false,
        }
    }
    fn ambiguous(source: NativeError) -> Self {
        Self {
            source,
            may_have_effects: true,
        }
    }
}
#[derive(Debug)]
enum ReadyProbe {
    Absent,
    Valid,
    Invalid(NativeError),
}
#[derive(Debug)]
pub(super) enum RunResolution {
    Committed {
        #[cfg(test)]
        previous: Option<String>,
    },
    Obsolete {
        #[cfg(test)]
        published: GenerationPaths,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PublicationMode {
    Publish,
    Recover,
}

impl ManagedStore {
    pub(super) fn publish_candidate_inner_typed(
        &self,
        workspace: &RunWorkspace,
        candidate_id: &str,
    ) -> Result<ManagedJanitorReport, PublicationFailure> {
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(|e| PublicationFailure::before(NativeError::InvalidInput(e)))?;
        let _state = self
            .open_state_lock(LockMode::Exclusive)
            .map_err(PublicationFailure::before)?;
        let mut active = self
            .read_active_generation()
            .map_err(PublicationFailure::before)?;
        let journal = workspace.journal().map_err(PublicationFailure::before)?;
        self.finish_run_transaction_locked(
            &journal,
            workspace.root(),
            &mut active,
            PublicationMode::Publish,
        )?;
        // No optional predecessor marker/removal occurs before the API proves
        // native coherence. Its NativeVerifiedGeneration capability is the
        // sole production entry to new Origin/FINAL disposition.
        let report = ManagedJanitorReport::complete();
        debug_assert_eq!(
            active.as_ref().map(|a| a.generation_id.as_str()),
            Some(candidate_id)
        );
        Ok(report)
    }

    pub(super) fn finish_run_transaction_locked(
        &self,
        journal: &RunJournal,
        run_root: &Path,
        active: &mut Option<ActiveGeneration>,
        mode: PublicationMode,
    ) -> Result<RunResolution, PublicationFailure> {
        let before = PublicationFailure::before;
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(|e| before(NativeError::InvalidInput(e)))?;
        let candidate_id = journal.candidate_generation_id.as_ref().ok_or_else(|| {
            before(NativeError::InvalidInput(
                "publishing run is missing its candidate generation".into(),
            ))
        })?;
        validate_generation_id(candidate_id).map_err(before)?;
        if let Some(base) = journal.base_generation_id.as_deref() {
            validate_generation_id(base).map_err(before)?;
        }
        let published = self.layout.generation(candidate_id).map_err(before)?;
        let active_id = active.as_ref().map(|a| a.generation_id.clone());
        if active_id.as_deref() == Some(candidate_id.as_str()) {
            Self::require_ready(&published).map_err(PublicationFailure::ambiguous)?;
            // Complete interrupted mandatory barriers without rewriting identity,
            // timestamps, metadata or READY. Readability is not a commit ack.
            sync_parent_dir(published.root()).map_err(PublicationFailure::ambiguous)?;
            self.complete_root_sync()
                .map_err(PublicationFailure::ambiguous)?;
            return Ok(RunResolution::Committed {
                #[cfg(test)]
                previous: journal.base_generation_id.clone(),
            });
        }
        if active_id != journal.base_generation_id {
            if mode == PublicationMode::Publish {
                return Err(before(NativeError::InvalidInput(
                    ManagedValidationError::StaleBaseGeneration {
                        expected: journal.base_generation_id.clone(),
                        found: active_id,
                    }
                    .to_string(),
                )));
            }
            if let Some(current) = active.as_ref() {
                Self::require_ready(
                    &self
                        .layout
                        .generation(&current.generation_id)
                        .map_err(before)?,
                )
                .map_err(before)?;
            } else {
                return Err(before(NativeError::InvalidInput(
                    "cannot resolve stale publishing evidence without a valid active generation"
                        .into(),
                )));
            }
            return Ok(RunResolution::Obsolete {
                #[cfg(test)]
                published,
            });
        }
        match Self::probe_ready(&published) {
            ReadyProbe::Invalid(error) => return Err(before(error)),
            ReadyProbe::Valid => {}
            ReadyProbe::Absent => {
                let staged = CandidateGenerationLayout::new(
                    run_root.join("candidate"),
                    candidate_id.clone(),
                )
                .generation_paths();
                Self::require_ready(&staged).map_err(before)?;
                self.promote_candidate_generation_locked(&staged, &published)
                    .map_err(PublicationFailure::ambiguous)?;
            }
        }
        // Recovered published-only state may still need promotion's directory
        // barriers; complete them before making its pointer authoritative.
        sync_parent_dir(published.root()).map_err(PublicationFailure::ambiguous)?;
        let activated = self
            .activate_published_generation_locked(&published)
            .map_err(PublicationFailure::ambiguous)?;
        *active = Some(activated);
        Ok(RunResolution::Committed {
            #[cfg(test)]
            previous: journal.base_generation_id.clone(),
        })
    }

    fn probe_ready(paths: &GenerationPaths) -> ReadyProbe {
        match fs::symlink_metadata(paths.root()) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => ReadyProbe::Absent,
            Err(error) => ReadyProbe::Invalid(error.into()),
            Ok(metadata) if !metadata.is_dir() || metadata.file_type().is_symlink() => {
                ReadyProbe::Invalid(NativeError::InvalidInput(format!(
                    "invalid generation root {}",
                    paths.root().display()
                )))
            }
            Ok(_) => match validate_ready_generation(paths) {
                Ok(()) => ReadyProbe::Valid,
                Err(error) => ReadyProbe::Invalid(error),
            },
        }
    }
    fn require_ready(paths: &GenerationPaths) -> Result<(), NativeError> {
        match Self::probe_ready(paths) {
            ReadyProbe::Valid => Ok(()),
            ReadyProbe::Invalid(error) => Err(error),
            ReadyProbe::Absent => Err(NativeError::InvalidInput(format!(
                "required generation is absent: {}",
                paths.root().display()
            ))),
        }
    }

    pub(super) fn promote_candidate_generation_locked(
        &self,
        staged: &GenerationPaths,
        published: &GenerationPaths,
    ) -> Result<(), NativeError> {
        validate_ready_generation(staged)?;
        if published.root().exists() {
            return Err(NativeError::InvalidInput(format!(
                "generation destination already exists: {}",
                published.root().display()
            )));
        }
        if let Some(parent) = published.root().parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(staged.root(), published.root())?;
        sync_parent_dir(published.root())?;
        Ok(())
    }

    fn activate_published_generation_locked(
        &self,
        published: &GenerationPaths,
    ) -> Result<ActiveGeneration, NativeError> {
        validate_ready_generation(published)?;
        let mut metadata = read_generation_metadata(published)?;
        let now_ms = unix_time_ms();
        metadata.published_at_ms = now_ms;
        write_json_atomically(&published.metadata_path(), &metadata)?;
        fs::write(published.ready_path(), format!("{now_ms}\n"))?;
        sync_dir(published.root())?;

        let active = ActiveGeneration {
            schema_version: MANAGED_SCHEMA_VERSION,
            generation_id: published.generation_id().to_string(),
            published_at: format!("unix:{now_ms}"),
            activated_at_ms: now_ms,
        };
        self.write_active_pointer(&active)?;
        self.complete_root_sync()?;
        Ok(active)
    }

    fn write_active_pointer(&self, active: &ActiveGeneration) -> Result<(), NativeError> {
        #[cfg(test)]
        if super::faults::has_pointer_rename_fault() {
            return crate::storage::atomic::write_json_atomically_with_fault(
                &self.layout.active_pointer_path(),
                active,
                crate::storage::atomic::AtomicWriteFailure::AfterRename,
            );
        }
        write_json_atomically(&self.layout.active_pointer_path(), active)
    }
    fn complete_root_sync(&self) -> Result<(), NativeError> {
        #[cfg(test)]
        super::faults::check_root_sync_fault(self.layout.storage_root())?;
        sync_dir(self.layout.storage_root())
    }
}

fn sync_parent_dir(path: &Path) -> Result<(), NativeError> {
    let parent = path.parent().ok_or_else(|| {
        NativeError::InvalidInput(format!("path {} has no parent", path.display()))
    })?;
    sync_dir(path)?;
    sync_dir(parent)?;
    Ok(())
}
