mod payload;

use super::super::super::super::locks::RootedDirectory;
use super::super::OriginPhase;
use super::OriginWriter;
use crate::error::NativeError;
use std::fs::File;

impl OriginWriter {
    pub(crate) fn complete(
        &mut self,
        directory: &RootedDirectory,
        payload: &File,
        len: u64,
        digest: [u8; 32],
    ) -> Result<(), NativeError> {
        if !self.usable || self.facts.phase != OriginPhase::Writing {
            return Err(NativeError::InvalidInput(
                "artifact_origin_incomplete_writer".into(),
            ));
        }
        let before = payload::written(&self.facts, directory, payload, (len, digest))?;
        directory.sync_namespace()?;
        self.append(OriginPhase::Complete, len, digest, Some(before))
    }
}
