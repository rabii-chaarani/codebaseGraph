mod receipt;

use super::super::super::super::locks::RootedDirectory;
use super::super::super::super::maintenance_controls::RootPublicationLease;
use super::{OriginPublication, OriginWriter};
use crate::error::NativeError;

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
