use super::*;
impl SetupPlan<'_> {
    pub(super) fn apply(&self) -> Result<SetupChanges, String> {
        // Reject unusable file-backed registrations before publishing the first snapshot.
        for path in self.before.registrations.keys() {
            super::super::files::check_replacement(path)?;
        }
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
