use super::*;

impl CandidateReservation {
    /// Reserve the actual inode before the first isolated native open. A
    /// metadata-only handle keeps it pinned without retaining write access.
    pub(crate) fn reserve(&self, path: &Path) -> Result<File, NativeError> {
        if path != self.path {
            return Err(unbound());
        }
        let root = self.root()?;
        let name = binding::name(path);
        let created = root.create_database(name)?;
        let pin = root.open_metadata_file(name)?;
        if file_identity(&created)? != file_identity(&pin)? {
            return Err(unbound());
        }
        Ok(pin)
    }
}
