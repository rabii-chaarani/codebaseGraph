use super::*;

impl Paths<'_> {
    pub(super) fn failure(
        &self,
        child: &mut PreparedChild,
        reason: &str,
        action: &str,
        error: String,
    ) -> NativeError {
        // A supervision failure does not establish emptiness. Explicitly
        // request teardown, and retain all proof on an unknown result.

        let cleanup = child.terminate(reason);
        if cleanup
            .as_ref()
            .is_ok_and(|outcome| outcome.containment_empty)
        {
            self.cleanup();
        }
        NativeError::Database(format!(
            "failed to {action} guarded Ladybug phase: {error}; cleanup: {cleanup:?}"
        ))
    }
    pub(super) fn cleanup(&self) {
        cleanup_phase_files(self.request, self.stderr);
        cleanup_phase_workspace(self.workspace);
    }
}
fn cleanup_phase_workspace(workspace: &Path) {
    // A registered root is disposed only through the bounded local lane.
    if !workspace.join(".workspace.binding").exists() {
        let _ = fs::remove_dir_all(workspace);
    }
}
