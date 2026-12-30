use super::*;
impl SetupPlan<'_> {
    pub(super) fn rollback(&self, error: String) -> Result<String, String> {
        self.restore_files()?;
        if !self.before.state_dir_existed && !crate::api::syntax_v6() {
            if let Err(cleanup) = remove_partial_state_tree(self.source_root, &self.paths.state_dir)
            {
                return Err(format!(
                    "{error}; cleanup failed for {}: {cleanup}",
                    self.paths.state_dir.display()
                ));
            }
        }
        Ok(self.message(error))
    }
}
