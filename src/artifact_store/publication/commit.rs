use super::*;

use crate::storage::maintenance::lifecycle::origin::OriginWriter;
impl Candidate<'_> {
    pub(super) fn commit(
        &self,
        publication: Option<&RootPublicationLease<'_, '_>>,
        temp_name: &str,
        payload: File,
        origin: Option<OriginWriter>,
        receipt_identity: Option<crate::storage::locks::FileIdentity>,
    ) -> Result<ArtifactWriteOutcome, NativeError> {
        // Windows cannot rename a directory containing open child files. Keep
        // real root/publication ownership and the pinned directory, while the
        // consumed creator supplies the only possible receipt continuation.
        let origin_publication = origin.and_then(OriginWriter::into_publication);
        drop(payload);

        match self.rename(temp_name) {
            Ok(()) => {
                self.confirm(receipt_identity)?;
                if let (Some(lease), Some(origin)) = (publication, origin_publication) {
                    let _ = trace_origin_result!("publication", origin.published(lease, self.temp));
                }
                Ok(ArtifactWriteOutcome::Written)
            }
            Err(error) => self.fallback(error, publication, temp_name, receipt_identity),
        }
    }

    fn rename(&self, temp_name: &str) -> std::io::Result<()> {
        self.root.rename_no_replace(
            temp_name.as_bytes(),
            self.prefix,
            self.key.as_bytes(),
            self.temp.identity(),
            crate::storage::locks::FixedControlKind::Directory,
        )
    }
    fn fallback(
        &self,
        error: std::io::Error,
        publication: Option<&RootPublicationLease<'_, '_>>,
        temp_name: &str,
        receipt_identity: Option<crate::storage::locks::FileIdentity>,
    ) -> Result<ArtifactWriteOutcome, NativeError> {
        let existing = self.existing(error, publication);
        cleanup_created(
            self.root,
            self.temp,
            temp_name.as_bytes(),
            self.payload_identity,
            receipt_identity,
        );
        existing
    }
}
