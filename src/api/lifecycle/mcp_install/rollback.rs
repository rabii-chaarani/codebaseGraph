use super::*;
impl InstallRollback<'_> {
    pub(super) fn finish(self, error: String) -> String {
        let mut errors = Vec::new();
        if let Err(cleanup) = self.restore_config() {
            errors.push(format!("config rollback failed: {cleanup}"));
        }
        restore::restore_files(&self.hooks, "hook", &mut errors);
        restore::restore_files(&self.registrations, "MCP registration", &mut errors);
        describe(error, errors, self.native_registration)
    }
}
pub(super) fn describe(
    error: String,
    mut errors: Vec<String>,
    native_registration: bool,
) -> String {
    if native_registration {
        errors.push(
                "native client registration rollback is best effort; inspect the host config if native installation ran"
                    .to_string(),
            );
    }
    if errors.is_empty() {
        error
    } else {
        format!("{error}; {}", errors.join("; "))
    }
}
