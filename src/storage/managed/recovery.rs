use super::generation::ActiveGeneration;
use super::publication::{PublicationMode, RunResolution};
use super::reports::{
    ManagedJanitorReport, ManagedJanitorStage, ManagedReconciliation, ManagedRecoveryReport,
};
use super::ManagedStore;
use crate::error::NativeError;
use crate::process_lifecycle::write_private_json_recorded;
use crate::storage::atomic::sync_dir;
use crate::storage::containment::probe_registry;
use crate::storage::locks::{
    try_open_existing_locked, try_open_locked, LockMode, LockedFile, WriterLease,
};
use crate::storage::maintenance_controls::{WorkspaceDisposition, WorkspaceRegistration};
use crate::storage::maintenance_ownership::{ReferenceDomain, ReferenceMutation};
use crate::storage::run_workspace::{RunJournal, RunPhase, RunWorkspace};
use std::fs;
use std::path::Path;

#[derive(Clone, Copy)]
pub(super) enum RecoveryMode {
    Required,
    #[cfg(test)]
    Cleanup,
}

impl ManagedStore {
    /// Committed readers resolve only required transactions. Optional generation
    /// metadata and janitor traversal never gate opening an existing graph.
    fn has_existing_run_work(&self) -> Result<bool, NativeError> {
        match fs::symlink_metadata(self.layout.runs_root()) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error.into()),
            Ok(_) => self.has_reference_run_work(),
        }
    }
    fn deferred_required_report(
        reason: &'static str,
        pending: bool,
        recovery_complete: bool,
    ) -> ManagedReconciliation {
        ManagedReconciliation::new(
            ManagedRecoveryReport {
                observation_complete: recovery_complete,
                ..ManagedRecoveryReport::default()
            },
            ManagedJanitorReport {
                deferred_reason: Some(reason),
                pending,
                ..ManagedJanitorReport::default()
            },
        )
    }
    pub(crate) fn recover_for_read(&self) -> Result<ManagedReconciliation, NativeError> {
        if !self.has_existing_run_work()? {
            return Ok(Self::deferred_required_report(
                "managed_janitor_deferred",
                false,
                true,
            ));
        }
        let Some(writer) = try_open_locked(self.layout.writer_lock_path(), LockMode::Exclusive)?
        else {
            return Ok(Self::deferred_required_report(
                "managed_writer_busy",
                true,
                false,
            ));
        };
        self.recover_required_with_owned_writer(&writer)
    }
    pub(super) fn recover_required_with_owned_writer(
        &self,
        _writer: &WriterLease,
    ) -> Result<ManagedReconciliation, NativeError> {
        let mut result = Self::deferred_required_report("managed_janitor_deferred", false, true);
        if !self.has_existing_run_work()? {
            return Ok(result);
        }
        result.janitor.pending = true;
        if !matches!(
            probe_registry(&self.layout.phase_workspace_root()),
            Ok(true)
        ) {
            return Ok(Self::deferred_required_report(
                "managed_containment_unresolved",
                true,
                false,
            ));
        }
        let domain = ReferenceDomain::managed(&self.layout)?;
        let _mutation = match ReferenceMutation::try_begin_in_domain(&domain) {
            Ok(Some(mutation)) => mutation,
            Ok(None) | Err(_) => {
                return Ok(Self::deferred_required_report(
                    "managed_reference_control_unavailable",
                    true,
                    false,
                ))
            }
        };
        let _state = self.open_state_lock(LockMode::Exclusive)?;
        let mut active = self.read_active_generation()?;
        self.recover_runs_locked_typed(
            &mut active,
            &mut result.janitor,
            &mut result.recovery,
            RecoveryMode::Required,
            &_mutation,
        )?;
        Ok(ManagedReconciliation::new(result.recovery, result.janitor))
    }

    pub(super) fn has_reference_run_work(&self) -> Result<bool, NativeError> {
        for entry in fs::read_dir(self.layout.runs_root())? {
            let entry = entry?;
            if entry.file_type()?.is_dir()
                && entry.file_name().to_string_lossy().starts_with("run-")
                && RunWorkspace::reference_domain(&entry.path())?.is_some()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) fn recover_runs_locked_typed(
        &self,
        active: &mut Option<ActiveGeneration>,
        report: &mut ManagedJanitorReport,
        recovery: &mut ManagedRecoveryReport,
        mode: RecoveryMode,
        mutation: &ReferenceMutation<'_>,
    ) -> Result<(), NativeError> {
        let runs_root = self.layout.runs_root();
        for entry in fs::read_dir(&runs_root)? {
            // A worker can finish and remove its run workspace after the
            // directory iterator yields an entry. Windows reports that
            // observation as ERROR_PATH_NOT_FOUND; only that race is benign.
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            let path = entry.path();
            let is_directory = match entry.file_type() {
                Ok(file_type) => file_type.is_dir(),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            if !is_directory {
                continue;
            }
            let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            if !name.starts_with("run-") {
                continue;
            }

            // Neither a vanished parent nor a lease removed by cooperative
            // retirement may be recreated by an ordinary recovery reader.
            let lease =
                match try_open_existing_locked(&path.join("lease.lock"), LockMode::Exclusive) {
                    Ok(Some(lease)) => lease,
                    Ok(None) => {
                        report.legacy.run_recovery.skipped_locked += 1;
                        recovery.skipped_locked += 1;
                        recovery.observation_complete = false;
                        continue;
                    }
                    Err(error) if is_not_found_error(&error) => continue,
                    Err(error) => return Err(error),
                };
            let expected_domain = ReferenceDomain::managed(&self.layout)?;
            match RunWorkspace::reference_domain(&path)? {
                Some(domain) if domain.same_scope(&expected_domain) => {}
                _ => {
                    report.legacy.run_recovery.skipped_locked += 1;
                    report.observation_complete = false;
                    recovery.skipped_locked += 1;
                    recovery.observation_complete = false;
                    continue;
                }
            }
            // Optional registration damage must not preempt required journal
            // replay. A validated owner-terminal control, however, is the
            // actual resolution receipt and prevents replay on later reads.
            let registration = match mode {
                RecoveryMode::Required => {
                    match WorkspaceRegistration::recover_run(
                        &path,
                        &expected_domain,
                        &lease,
                        mutation,
                    )
                    .and_then(|registration| {
                        let terminal = registration
                            .as_ref()
                            .map(|registration| registration.terminal_complete())
                            .transpose()?
                            .unwrap_or(false);
                        Ok((registration, terminal))
                    }) {
                        Ok((_, true)) => {
                            report.pending = true;
                            report.observation_complete = false;
                            continue;
                        }
                        Ok((registration, false)) => registration,
                        Err(error) => {
                            report.issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
                            None
                        }
                    }
                }
                #[cfg(test)]
                RecoveryMode::Cleanup => None,
            };
            let journal = match read_run_journal_or_default(&path, name) {
                Ok(journal) => journal,
                Err(error) if is_not_found_error(&error) => {
                    drop(lease);
                    continue;
                }
                Err(error) => return Err(error),
            };
            let resolution = if matches!(journal.phase, RunPhase::Publishing | RunPhase::Published)
            {
                match self.finish_run_transaction_locked(
                    &journal,
                    &path,
                    active,
                    PublicationMode::Recover,
                ) {
                    Ok(resolution) => {
                        report.legacy.run_recovery.publishing_recovered += 1;
                        recovery.publishing_recovered += 1;
                        Some(resolution)
                    }
                    Err(failure) => return Err(failure.source),
                }
            } else {
                None
            };
            match mode {
                RecoveryMode::Required => {
                    if let (Some(registration), Some(resolution)) = (registration, resolution) {
                        if let Err(error) = record_recovered_run(
                            &path,
                            &registration,
                            &lease,
                            mutation,
                            &journal,
                            resolution,
                            active.as_ref(),
                        ) {
                            report.issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
                        }
                    }
                    // Retaining a resolved run for bounded collection does not
                    // invent a skipped/live recovery lock.
                    report.pending = true;
                    report.observation_complete = false;
                }
                #[cfg(test)]
                RecoveryMode::Cleanup => {
                    drop(lease);
                    self.cleanup_recovered_run(
                        &path,
                        resolution,
                        active
                            .as_ref()
                            .map(|generation| generation.generation_id.as_str()),
                        report,
                    );
                }
            }
        }
        Ok(())
    }
}

fn record_recovered_run(
    path: &Path,
    registration: &WorkspaceRegistration,
    lease: &LockedFile,
    mutation: &ReferenceMutation<'_>,
    journal: &RunJournal,
    resolution: RunResolution,
    active: Option<&ActiveGeneration>,
) -> Result<(), NativeError> {
    let (phase, disposition) = match resolution {
        RunResolution::Committed { .. } => {
            (RunPhase::Published, WorkspaceDisposition::PublishedConsumed)
        }
        RunResolution::Obsolete { .. } => {
            (RunPhase::Failed, WorkspaceDisposition::AbortedNotPublished)
        }
    };
    registration.source_change(lease, mutation, false, true)?;
    // The old publishing journal is neither metadata ownership nor a
    // terminal receipt. Record the resolved journal under a new creator token.
    let resolved = RunJournal {
        run_id: journal.run_id.clone(),
        phase,
        base_generation_id: journal.base_generation_id.clone(),
        candidate_generation_id: journal.candidate_generation_id.clone(),
        active_generation_id: active.map(|generation| generation.generation_id.clone()),
        last_error: None,
    };
    let publication = write_private_json_recorded(&path.join("journal.json"), &resolved)
        .map_err(NativeError::InvalidInput)?
        .ok_or_else(|| {
            NativeError::InvalidInput("recovered journal creation is unverified".into())
        })?;
    registration.record_metadata(lease, mutation, &publication)?;
    sync_dir(path)?;
    registration.terminal(lease, mutation, disposition)
}

fn read_run_journal_or_default(path: &Path, name: &str) -> Result<RunJournal, NativeError> {
    let journal_path = path.join("journal.json");
    let text = match fs::read_to_string(&journal_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(RunJournal {
                run_id: name.trim_start_matches("run-").to_string(),
                phase: RunPhase::CleanupPending,
                base_generation_id: None,
                candidate_generation_id: None,
                active_generation_id: None,
                last_error: Some("missing journal".to_string()),
            });
        }
        Err(error) => return Err(error.into()),
    };
    Ok(serde_json::from_str(&text)?)
}

fn is_not_found_error(error: &NativeError) -> bool {
    matches!(error, NativeError::Io(error) if error.kind() == std::io::ErrorKind::NotFound)
}
