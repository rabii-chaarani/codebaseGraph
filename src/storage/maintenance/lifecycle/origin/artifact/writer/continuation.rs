mod receipt;

use super::{OriginPublication, OriginWriter};
use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::controls::RootPublicationLease;

impl OriginPublication {
    pub(crate) fn published(
        self,
        lease: &RootPublicationLease<'_, '_>,
        directory: &RootedDirectory,
    ) -> Result<(), NativeError> {
        if directory.identity() != self.facts.directory {
            return Err(NativeError::InvalidInput(
                "artifact_origin_publication_changed".into(),
            ));
        }
        let file = receipt::reopen(directory, self.facts)?;
        OriginWriter {
            file,
            facts: self.facts,
            usable: true,
        }
        .published(lease, directory)
    }
}
