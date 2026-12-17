use super::*;
impl SetupPlan<'_> {
    pub(super) fn apply(&self) -> Result<SetupChanges, String> {
        fs::create_dir_all(&self.paths.state_dir).map_err(|error| {
            format!(
                "failed to create state directory {}: {error}",
                self.paths.state_dir.display()
            )
        })?;
        match self.write() {
            Ok(changes) => Ok(changes),
            Err(error) => Err(self.rollback(error)?),
        }
    }
}
