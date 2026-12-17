use super::*;

impl Candidate<'_> {
    pub(super) fn reuse(
        &self,
        directory: &RootedDirectory,
        existing: &File,
        lease: Option<&RootPublicationLease<'_, '_>>,
    ) -> Result<ArtifactWriteOutcome, NativeError> {
        let payload = self.open_payload()?;
        if !same_file_bytes(existing, &payload)? {
            return Err(NativeError::InvalidInput(
                "artifact_existing_payload_differs_or_unproven".into(),
            ));
        }
        if self.prefix.open_directory(self.key.as_bytes())?.identity() != directory.identity() {
            return Err(NativeError::InvalidInput(
                "artifact_existing_directory_changed".into(),
            ));
        }
        // A genuine fresh byte-equal producer can attest this one
        // payload, never the existing directory or its neighbors.

        if let Some(lease) = lease {
            self.attest(lease, directory, existing);
        }
        Ok(ArtifactWriteOutcome::Reused)
    }
}
