mod binding;
mod checkpoint;

use super::super::super::super::locks::RootedDirectory;
use super::super::super::super::maintenance_controls::RootPublicationLease;
use super::super::OriginPhase;
use super::OriginWriter;
use crate::error::NativeError;

impl OriginWriter {
    pub(crate) fn published(
        &mut self,
        lease: &RootPublicationLease<'_, '_>,
        directory: &RootedDirectory,
    ) -> Result<(), NativeError> {
        binding::verify(&self.facts, lease, directory)?;
        let before = checkpoint::read(&self.facts, directory)?;
        self.append(
            OriginPhase::Published,
            self.facts.byte_len,
            self.facts.payload_sha256,
            Some(before),
        )
    }
}
