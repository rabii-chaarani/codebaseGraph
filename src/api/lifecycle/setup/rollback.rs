use super::*;
impl SetupPlan<'_> {
    pub(super) fn rollback(&self, error: String) -> Result<String, String> {
        let daemon_cleanup = self.rollback_daemon();
        self.restore_files()?;
        if !self.before.state_dir_existed {
            if let Err(cleanup) = remove_partial_state_tree(self.source_root, &self.paths.state_dir)
            {
                return Err(format!(
                    "{error}; cleanup failed for {}: {cleanup}",
                    self.paths.state_dir.display()
                ));
            }
        }
        Ok(self.message(describe(error, daemon_cleanup)))
    }
}
pub(super) fn describe(error: String, daemon_cleanup: Option<String>) -> String {
    match daemon_cleanup {
        Some(cleanup) => format!("{error}; daemon rollback failed: {cleanup}"),
        None => error,
    }
}
