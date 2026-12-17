use super::*;

pub(super) fn record(stderr_path: &Path) {
    if let Ok(Some(output)) =
        crate::storage::maintenance::lifecycle::controls::WorkspaceOutputFile::create_new(
            stderr_path,
        )
    {
        // The guardian will append accepted OS bytes to this exact inode.
        // Bound creation provenance owns incomplete output; it does not
        // certify loader usability or pretend to hash child-owned writes.
        let _ = crate::storage::maintenance::lifecycle::origin::record_created_workspace_output(
            &output,
        );
    }
}
