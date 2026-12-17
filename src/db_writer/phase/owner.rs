use super::*;
impl PhaseWorkspaceOwner {
    pub(super) fn finish_if_empty(self) {
        let _ = self.registration.terminal(
            &self.owner,
            &self.mutation,
            crate::storage::maintenance::lifecycle::controls::WorkspaceDisposition::AbortedNotPublished,
        );
    }
}
pub(super) fn cleanup_phase_files(request_path: &Path, stderr_path: &Path) {
    let _ = fs::remove_file(request_path);
    let _ = fs::remove_file(stderr_path);
}
