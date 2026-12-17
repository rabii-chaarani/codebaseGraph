use super::*;
impl Candidate<'_> {
    pub(super) fn current(&self, directory: &RootedDirectory) -> Result<bool, NativeError> {
        Ok(publication_parent_is_current(
            self.root_path,
            self.root,
            &self.key.as_bytes()[..2],
            self.prefix,
        )? && self.prefix.open_directory(self.key.as_bytes())?.identity()
            == directory.identity())
    }
    pub(super) fn verify_restored(&self, directory: &RootedDirectory) -> Result<(), NativeError> {
        if !self.current(directory)?
            || file_identity(&directory.open_readonly_file(ENVELOPE_FILE_NAME.as_bytes())?)?
                != self.payload_identity
        {
            return Err(NativeError::InvalidInput(
                "artifact_published_incarnation_changed".into(),
            ));
        }
        Ok(())
    }
}
