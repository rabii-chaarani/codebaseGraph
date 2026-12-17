use super::*;
impl InstallRollback<'_> {
    pub(super) fn finish(
        self,
        error: String,
        daemon: Option<&Value>,
        setup_path: Option<&Path>,
    ) -> String {
        let mut errors = Vec::new();
        if let Some(path) =
            setup_path.filter(|_| daemon.is_some_and(|payload| payload["action"] == "started"))
        {
            if let Err(cleanup) = stop_managed_daemon(path, true, false) {
                errors.push(format!("daemon rollback failed: {cleanup}"));
            }
        }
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
