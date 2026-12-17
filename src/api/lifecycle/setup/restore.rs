use super::*;
impl SetupPlan<'_> {
    pub(super) fn restore_files(&self) -> Result<(), String> {
        restore_file(&self.paths.config_path, self.before.config.as_deref())?;
        for (path, previous) in &self.before.hooks {
            restore_file(path, previous.as_deref())?;
        }
        for (path, previous) in &self.before.registrations {
            restore_file(path, previous.as_deref())?;
        }
        if let Some((path, previous)) = &self.before.instructions {
            restore_file(path, previous.as_deref())?;
        }
        Ok(())
    }
}
