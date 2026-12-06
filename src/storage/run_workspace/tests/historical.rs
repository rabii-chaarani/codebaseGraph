use crate::error::NativeError;
use crate::storage::locks::{try_open_locked_in_existing_parent, LockMode};
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use crate::storage::run_workspace::{
    cleanup::remove_run_tree, ensure_persisted_cleanup_allowed, scope::read_reference_scope,
    RunJournal, RunPhase, RunWorkspace, RunWorkspaceRecovery,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

impl RunWorkspace {
    // Only legacy/test fixtures may create a workspace without an association;
    // production callers must supply their actual reference domain.
    pub(crate) fn create(
        runs_root: impl AsRef<Path>,
        base_generation_id: Option<String>,
    ) -> Result<Self, NativeError> {
        Self::create_inner(runs_root.as_ref(), None, base_generation_id)
    }

    pub(crate) fn abandon_for_test(mut self) -> PathBuf {
        self.finished = true;
        drop(self.lease.take());
        self.root.clone()
    }

    /// Publish the actual owner-terminal event and retain its registered root
    /// for bounded collection. No path/receipt supplied by a caller is adopted.
    pub(crate) fn retire_for_maintenance(mut self) -> Result<PathBuf, NativeError> {
        if self.workspace_registration.is_none() {
            return Err(NativeError::InvalidInput(
                "workspace ownership is unverified".into(),
            ));
        }
        self.finish_inner(None)?;
        Ok(self.root.clone())
    }

    pub(crate) fn cleanup_orphans(
        runs_root: impl AsRef<Path>,
    ) -> Result<RunWorkspaceRecovery, NativeError> {
        let runs_root = runs_root.as_ref();
        if !runs_root.exists() {
            return Ok(RunWorkspaceRecovery::default());
        }

        let mut report = RunWorkspaceRecovery::default();
        for entry in fs::read_dir(runs_root)? {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            if !name.starts_with("run-") {
                continue;
            }

            let lease_path = path.join("lease.lock");
            let lease = match try_open_locked_in_existing_parent(&lease_path, LockMode::Exclusive) {
                Ok(Some(lease)) => lease,
                Err(NativeError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
                Ok(None) => {
                    report.skipped_locked += 1;
                    continue;
                }
            };
            if ensure_persisted_cleanup_allowed(&path).is_err() {
                report.skipped_locked += 1;
                continue;
            }
            let domain = match read_reference_scope(&path) {
                Ok(Some(domain)) => domain,
                _ => {
                    report.skipped_locked += 1;
                    continue;
                }
            };
            let _mutation = match ReferenceMutation::begin_in_domain(&domain) {
                Ok(mutation) => mutation,
                Err(_) => {
                    report.skipped_locked += 1;
                    continue;
                }
            };
            let journal = read_orphan_journal(&path, name)?;
            if journal.phase == RunPhase::Publishing {
                report.publishing_recovered += 1;
            }
            drop(lease);
            remove_run_tree(&path)?;
            report.deleted += 1;
        }
        Ok(report)
    }
}

fn read_orphan_journal(path: &Path, name: &str) -> Result<RunJournal, NativeError> {
    let journal_path = path.join("journal.json");
    if !journal_path.exists() {
        return Ok(RunJournal {
            run_id: name.trim_start_matches("run-").to_string(),
            phase: RunPhase::CleanupPending,
            base_generation_id: None,
            candidate_generation_id: None,
            active_generation_id: None,
            last_error: Some("missing journal".to_string()),
        });
    }
    let text = fs::read_to_string(journal_path)?;
    Ok(serde_json::from_str(&text)?)
}
