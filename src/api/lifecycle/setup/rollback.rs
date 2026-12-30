use super::*;
impl SetupPlan<'_> {
    pub(super) fn rollback(&self, error: String) -> Result<String, String> {
        self.restore_files()?;
        Ok(self.message(error))
    }
}
