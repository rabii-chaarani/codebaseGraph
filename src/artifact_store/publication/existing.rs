use super::*;

impl Candidate<'_> {
    pub(super) fn existing(
        &self,
        error: std::io::Error,
        lease: Option<&RootPublicationLease<'_, '_>>,
    ) -> Result<ArtifactWriteOutcome, NativeError> {
        let directory = self
            .prefix
            .open_directory(self.key.as_bytes())
            .map_err(|_| NativeError::Io(error))?;
        match directory.open_readonly_file(ENVELOPE_FILE_NAME.as_bytes()) {
            Ok(existing) => self.reuse(&directory, &existing, lease),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let Some(lease) = lease else {
                    return Err(error.into());
                };
                if !crate::storage::maintenance::lifecycle::origin::observe_published_origin_without_payload(
lease,self.root,&directory,decode_key(self.key))?{return Err(error.into());}
                self.restore(&directory)
            }
            Err(error) => Err(error.into()),
        }
    }
}
