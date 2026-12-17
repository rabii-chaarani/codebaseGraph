use super::*;

use crate::storage::maintenance::lifecycle::origin::{OriginWriter, ORIGIN_NAME};
pub(super) fn absent(result: std::io::Result<File>) -> bool {
    matches!(result,Err(error) if error.kind()==std::io::ErrorKind::NotFound)
}
impl Candidate<'_> {
    pub(super) fn attest(
        &self,
        lease: &RootPublicationLease<'_, '_>,
        directory: &RootedDirectory,
        existing: &File,
    ) {
        if !absent(directory.open_readonly_file(ORIGIN_NAME)) {
            return;
        }
        let accepted = self.accepted;
        if let Ok(mut reused) = OriginWriter::create(
            lease,
            directory,
            existing,
            decode_key(self.key),
            false,
            false,
        ) {
            if reused.writing().is_ok()
                && reused
                    .complete(directory, existing, accepted.0, accepted.1)
                    .is_ok()
            {
                let _ = reused.published(lease, directory);
            }
        }
    }
}
