use super::*;

impl Candidate<'_> {
    pub(super) fn confirm(
        &self,
        receipt_identity: Option<crate::storage::locks::FileIdentity>,
    ) -> Result<(), NativeError> {
        #[cfg(test)]
        producer_hook("published", self.temp);
        if !self.current(self.temp)? {
            return Err(NativeError::InvalidInput(
                "artifact_published_incarnation_changed".into(),
            ));
        }
        verify_created_shape(self.temp, self.payload_identity, receipt_identity)?;
        // A real publication durability error remains a primary error;
        // optional origin completion never changes an accepted result.
        self.prefix.sync_namespace()?;
        self.root.sync_namespace()?;

        Ok(())
    }
}
