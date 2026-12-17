use super::*;

impl Candidate<'_> {
    pub(super) fn open_payload(&self) -> Result<File, NativeError> {
        let payload = self
            .temp
            .open_readonly_file(ENVELOPE_FILE_NAME.as_bytes())?;
        if file_identity(&payload)? != self.payload_identity {
            return Err(NativeError::InvalidInput(
                "artifact_temporary_payload_changed".into(),
            ));
        }
        Ok(payload)
    }
}
