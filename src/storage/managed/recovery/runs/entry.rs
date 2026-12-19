mod directory;

use super::super::RecoveryMode;
use super::progress::RecoveryProgress;
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use crate::storage::managed::{
    generation::ActiveGeneration,
    reports::{ManagedJanitorReport, ManagedRecoveryReport},
    ManagedStore,
};
use std::fs;

impl ManagedStore {
    pub(in crate::storage::managed) fn recover_runs_locked_typed(
        &self,
        active: &mut Option<ActiveGeneration>,
        report: &mut ManagedJanitorReport,
        recovery: &mut ManagedRecoveryReport,
        mode: RecoveryMode,
        mutation: &ReferenceMutation<'_>,
    ) -> Result<bool, NativeError> {
        let mut progress = RecoveryProgress {
            required_replay_complete: true,
            active,
            report,
            recovery,
        };
        for entry in fs::read_dir(self.layout.runs_root())? {
            let Some(path) = directory::observed_directory(entry)? else {
                continue;
            };
            let Some(name) = path
                .file_name()
                .and_then(|value| value.to_str())
                .filter(|name| name.starts_with("run-"))
            else {
                continue;
            };
            self.recover_run(&path, name, &mut progress, mode, mutation)?;
        }
        Ok(progress.required_replay_complete)
    }
}
