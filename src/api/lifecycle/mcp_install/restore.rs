use super::*;
impl InstallRollback<'_> {
    pub(super) fn restore_config(&self) -> Result<(), String> {
        match &self.config {
            Some((path, previous)) => restore_file(path, previous.as_deref()),
            None => Ok(()),
        }
    }
}
pub(super) fn restore_files(snapshots: &FileSnapshots, label: &str, errors: &mut Vec<String>) {
    for (path, previous) in snapshots {
        if let Err(cleanup) = restore_file(path, previous.as_deref()) {
            errors.push(format!("{label} rollback failed: {cleanup}"));
        }
    }
}
