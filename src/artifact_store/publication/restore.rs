use super::*;

impl Candidate<'_> {
    pub(super) fn restore(
        &self,
        directory: &RootedDirectory,
    ) -> Result<ArtifactWriteOutcome, NativeError> {
        // Retirement can leave this exact key directory and
        // its old receipt behind after removing the payload.
        // Publish only our newly created inode into the absent
        // leaf; existing provenance and neighbors stay intact.

        if !self.current(directory)? {
            return Err(NativeError::InvalidInput(
                "artifact_publication_parent_changed".into(),
            ));
        }
        self.temp.rename_no_replace(
            ENVELOPE_FILE_NAME.as_bytes(),
            directory,
            ENVELOPE_FILE_NAME.as_bytes(),
            self.payload_identity,
            crate::storage::locks::FixedControlKind::File,
        )?;

        self.verify_restored(directory)?;
        directory.sync_namespace()?;
        self.temp.sync_namespace()?;
        // The temporary receipt binds its original directory.
        // It cannot attest this existing directory, and any
        // older receipt cannot attest the new payload inode.
        Ok(ArtifactWriteOutcome::Written)
    }
}
