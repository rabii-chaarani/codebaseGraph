//! Legacy eager cleanup retained for storage tests. Production recovery leaves
//! terminal work for the bounded maintenance controller.

use super::faults::{managed_fault, ManagedFault};
use super::generation::{
    bundle::ensure_directory_without_symlinks, unix_time_ms, GenerationRetirement,
    MANAGED_SCHEMA_VERSION,
};
use super::publication::transaction::RunResolution;
use super::recovery::RecoveryMode;
use super::reports::{
    ManagedCleanupReport, ManagedJanitorReport, ManagedJanitorStage, ManagedReconciliation,
    ManagedRecoveryReport,
};
use super::ManagedStore;
use crate::error::NativeError;
use crate::storage::atomic::{sync_dir, write_json_atomically};
use crate::storage::containment::probe_registry;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::locks::{try_open_locked, LockMode, WriterLease};
use crate::storage::run_workspace::{ensure_persisted_cleanup_allowed, remove_run_root_confined};
use std::fs;
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

impl ManagedStore {
    pub(crate) fn cleanup(&self) -> Result<ManagedCleanupReport, NativeError> {
        self.cleanup_typed()?.janitor.into_legacy()
    }
    pub(crate) fn cleanup_typed(&self) -> Result<ManagedReconciliation, NativeError> {
        self.ensure_layout()?;
        let Some(writer) = try_open_locked(self.layout.writer_lock_path(), LockMode::Exclusive)?
        else {
            return self.pending_reconciliation("managed_writer_busy");
        };
        self.cleanup_with_owned_writer_typed(&writer)
    }
    pub(super) fn cleanup_with_owned_writer_typed(
        &self,
        _writer: &WriterLease,
    ) -> Result<ManagedReconciliation, NativeError> {
        let run_work = self.has_reference_run_work()?;
        let active_before = self.read_active_with_shared_lock()?;
        let mut report = ManagedJanitorReport::complete();
        let generation_work = match self
            .has_generation_cleanup_work(active_before.as_ref().map(|a| a.generation_id.as_str()))
        {
            Ok(work) => work,
            Err(error) => {
                report.issue(ManagedJanitorStage::GenerationEnumeration, error, true);
                report.observation_complete = false;
                false
            }
        };
        if !run_work && !generation_work {
            let observed = self.pending_reconciliation("managed_cleanup_observation")?;
            report.merge_latest(observed.janitor);
            return Ok(ManagedReconciliation::new(observed.recovery, report));
        }
        if !matches!(
            probe_registry(&self.layout.phase_workspace_root()),
            Ok(true)
        ) {
            let mut deferred = self.pending_reconciliation("managed_containment_unresolved")?;
            report.merge_latest(deferred.janitor);
            report.observation_complete = false;
            deferred = ManagedReconciliation::new(deferred.recovery, report);
            return Ok(deferred);
        }
        let domain = match ReferenceDomain::managed(&self.layout) {
            Ok(domain) => domain,
            Err(_) => {
                return self.pending_reconciliation_with_issue(
                    "managed_reference_control_unavailable",
                    report,
                )
            }
        };
        let _mutation = match ReferenceMutation::try_begin_in_domain(&domain) {
            Ok(Some(mutation)) => mutation,
            Ok(None) | Err(_) => {
                return self.pending_reconciliation_with_issue(
                    "managed_reference_control_unavailable",
                    report,
                )
            }
        };
        let _state = self.open_state_lock(LockMode::Exclusive)?;
        let mut active = self.read_active_generation()?;
        let mut recovery = ManagedRecoveryReport {
            observation_complete: true,
            ..ManagedRecoveryReport::default()
        };
        self.recover_runs_locked_typed(
            &mut active,
            &mut report,
            &mut recovery,
            RecoveryMode::Cleanup,
            &_mutation,
        )
        .map_err(|primary| append_janitor_secondary(primary, &mut report))?;
        if report.first_issue.is_none() {
            if let Err(error) = self.collect_retired_generations_locked(
                active.as_ref().map(|a| a.generation_id.as_str()),
                &mut report.legacy,
            ) {
                report.issue(ManagedJanitorStage::RetiredGenerationRemoval, error, true);
                report.observation_complete = false;
            }
        } else {
            report.pending = true;
            report.observation_complete = false;
        }
        report.legacy.retired_generations_deleted = report.legacy.retired_deleted;
        report.legacy.retired_generations_pending = report.legacy.retired_pending;
        report.pending |=
            report.legacy.retired_pending > 0 || report.legacy.run_recovery.skipped_locked > 0;
        Ok(ManagedReconciliation::new(recovery, report))
    }
    fn pending_reconciliation_with_issue(
        &self,
        reason: &'static str,
        mut issue: ManagedJanitorReport,
    ) -> Result<ManagedReconciliation, NativeError> {
        let observed = self.pending_reconciliation(reason)?;
        issue.merge_latest(observed.janitor);
        issue.observation_complete = false;
        Ok(ManagedReconciliation::new(observed.recovery, issue))
    }

    fn has_generation_cleanup_work(&self, active: Option<&str>) -> Result<bool, NativeError> {
        managed_fault(ManagedFault::GenerationScan)?;
        for entry in fs::read_dir(self.layout.generations_root())? {
            let entry = entry?;
            if !entry.file_type()?.is_dir()
                || active.is_some_and(|id| entry.file_name() == format!("gen-{id}").as_str())
            {
                continue;
            }
            let retired = match fs::symlink_metadata(entry.path().join("retired.json")) {
                Ok(_) => true,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
                Err(e) => return Err(e.into()),
            };
            let ready = match fs::symlink_metadata(entry.path().join("READY")) {
                Ok(_) => true,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
                Err(e) => return Err(e.into()),
            };
            if retired || !ready {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn pending_reconciliation(
        &self,
        reason: &'static str,
    ) -> Result<ManagedReconciliation, NativeError> {
        let mut report = ManagedJanitorReport::complete();
        report.deferred_reason = Some(reason);
        for entry in fs::read_dir(self.layout.runs_root())? {
            let entry = match entry {
                Ok(e) => e,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            };
            match entry.file_type() {
                Ok(kind)
                    if kind.is_dir() && entry.file_name().to_string_lossy().starts_with("run-") =>
                {
                    report.legacy.run_recovery.skipped_locked += 1
                }
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        let active = self.read_active_generation()?;
        let generation_observation = (|| -> Result<(), NativeError> {
            managed_fault(ManagedFault::GenerationScan)?;
            for entry in fs::read_dir(self.layout.generations_root())? {
                let entry = entry?;
                if !entry.file_type()?.is_dir() {
                    continue;
                }
                if active.as_ref().is_some_and(|a| {
                    entry.file_name() == format!("gen-{}", a.generation_id).as_str()
                }) {
                    continue;
                }
                match fs::symlink_metadata(entry.path().join("retired.json")) {
                    Ok(meta) if meta.is_file() => report.legacy.retired_pending += 1,
                    Ok(_) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.into()),
                }
            }
            Ok(())
        })();
        if let Err(error) = generation_observation {
            report.issue(ManagedJanitorStage::GenerationEnumeration, error, true);
            report.observation_complete = false;
        }
        report.legacy.retired_generations_pending = report.legacy.retired_pending;
        report.pending |=
            report.legacy.run_recovery.skipped_locked > 0 || report.legacy.retired_pending > 0;
        let recovery = ManagedRecoveryReport {
            publishing_recovered: 0,
            skipped_locked: report.legacy.run_recovery.skipped_locked,
            observation_complete: reason == "managed_cleanup_observation"
                && report.legacy.run_recovery.skipped_locked == 0,
        };
        if reason != "managed_cleanup_observation" {
            report.observation_complete = false;
        }
        Ok(ManagedReconciliation::new(recovery, report))
    }

    pub(super) fn cleanup_recovered_run(
        &self,
        path: &Path,
        resolution: Option<RunResolution>,
        active_id: Option<&str>,
        report: &mut ManagedJanitorReport,
    ) {
        if let Some(resolution) = resolution {
            self.finish_run_janitor_locked(path, resolution, active_id, report);
        } else if report.first_issue.is_none() {
            match ensure_persisted_cleanup_allowed(path)
                .and_then(|()| remove_run_root_confined(path, &self.layout.runs_root()))
            {
                Ok(()) => report.legacy.run_recovery.deleted += 1,
                Err(error) => {
                    report.issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
                    report.legacy.run_recovery.skipped_locked += 1;
                }
            }
        } else {
            report.legacy.run_recovery.skipped_locked += 1;
            report.pending = true;
        }
    }

    fn finish_run_janitor_locked(
        &self,
        run_root: &Path,
        resolution: RunResolution,
        active_id: Option<&str>,
        report: &mut ManagedJanitorReport,
    ) {
        if report.first_issue.is_some() {
            report.legacy.run_recovery.skipped_locked += 1;
            report.pending = true;
            return;
        }
        if let Err(error) = ensure_persisted_cleanup_allowed(run_root) {
            report.issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
            report.legacy.run_recovery.skipped_locked += 1;
            return;
        }
        let action = match resolution {
            RunResolution::Committed { previous } => self
                .finalize_previous_retirement(previous.as_deref())
                .map_err(|e| (ManagedJanitorStage::PreviousRetirementMarker, e)),
            RunResolution::Obsolete { published } => (|| -> Result<(), NativeError> {
                if published.root().exists() {
                    write_json_atomically(
                        &published.retired_path(),
                        &GenerationRetirement {
                            schema_version: MANAGED_SCHEMA_VERSION,
                            retired_at_ms: unix_time_ms(),
                        },
                    )?;
                    self.retire_or_delete_generation_locked(&published, active_id)?;
                }
                Ok(())
            })()
            .map_err(|e| (ManagedJanitorStage::RetiredGenerationRemoval, e)),
        };
        if let Err((stage, error)) = action {
            report.issue(stage, error, true);
            report.legacy.run_recovery.skipped_locked += 1;
            return;
        }
        match remove_run_root_confined(run_root, &self.layout.runs_root()) {
            Ok(()) => report.legacy.run_recovery.deleted += 1,
            Err(error) => {
                report.issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
                report.legacy.run_recovery.skipped_locked += 1;
            }
        }
    }

    pub(super) fn finalize_previous_retirement(
        &self,
        previous_active_id: Option<&str>,
    ) -> Result<(), NativeError> {
        if let Some(previous_id) = previous_active_id {
            let retired = self.layout.generation(previous_id)?;
            if retired.root().exists() {
                write_json_atomically(
                    &retired.retired_path(),
                    &GenerationRetirement {
                        schema_version: MANAGED_SCHEMA_VERSION,
                        retired_at_ms: unix_time_ms(),
                    },
                )?;
                sync_dir(retired.root())?;
            }
        }
        Ok(())
    }

    fn collect_retired_generations_locked(
        &self,
        active_id: Option<&str>,
        report: &mut ManagedCleanupReport,
    ) -> Result<(), NativeError> {
        managed_fault(ManagedFault::GenerationScan)?;
        let generations_root = self.layout.generations_root();
        if !generations_root.exists() {
            return Ok(());
        }
        for entry in fs::read_dir(generations_root)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            if !name.starts_with("gen-") {
                continue;
            }
            let generation_id = name.trim_start_matches("gen-");
            if active_id == Some(generation_id) {
                continue;
            }
            let generation = self.layout.generation(generation_id)?;
            self.retire_or_delete_generation_locked(&generation, active_id)?;
            if generation.root().exists() {
                report.retired_pending += 1;
            } else {
                report.retired_deleted += 1;
            }
        }
        Ok(())
    }

    fn retire_or_delete_generation_locked(
        &self,
        generation: &GenerationPaths,
        active_id: Option<&str>,
    ) -> Result<(), NativeError> {
        if active_id == Some(generation.generation_id()) || !generation.root().exists() {
            return Ok(());
        }
        let should_collect =
            generation.retired_path().exists() || !generation.ready_path().exists();
        if !should_collect {
            return Ok(());
        }
        if let Some(lease) = try_open_locked(generation.lease_path(), LockMode::Exclusive)? {
            drop(lease);
            ensure_directory_without_symlinks(generation.root())?;
            let removal = remove_path_without_symlinks(generation.root());
            // Windows can report ACCESS_DENIED (5) or SHARING_VIOLATION (32)
            // while a reader still has a database file open after releasing
            // its generation lease. Retry collection on the next cleanup.
            #[cfg(windows)]
            if matches!(&removal, Err(NativeError::Io(io)) if matches!(io.raw_os_error(), Some(5 | 32)))
            {
                // The recursive delete may already have removed the
                // retirement marker. Restore it so a later cleanup will
                // retry even if the ready marker survived.
                write_json_atomically(
                    &generation.retired_path(),
                    &GenerationRetirement {
                        schema_version: MANAGED_SCHEMA_VERSION,
                        retired_at_ms: unix_time_ms(),
                    },
                )?;
                return Ok(());
            }
            removal?;
        }
        Ok(())
    }
}

fn remove_path_without_symlinks(path: &Path) -> Result<(), NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "refusing to remove symlinked path {}",
            path.display()
        )));
    }
    if metadata.is_dir() {
        for entry in fs::read_dir(path)? {
            remove_path_without_symlinks(&entry?.path())?;
        }
        fs::remove_dir(path)?;
    } else {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn append_janitor_secondary(
    primary: NativeError,
    report: &mut ManagedJanitorReport,
) -> NativeError {
    match report.first_issue.take() {
        None => primary,
        Some(issue) => {
            NativeError::InvalidInput(format!("{primary}; cleanup failed: {}", issue.source))
        }
    }
}
