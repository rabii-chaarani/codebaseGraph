use super::super::super::super::{io, key::encode_key, RootedDirectory};
use super::super::{ArtifactSlot, CandidateError};
use super::CandidateLeaf;
use crate::storage::maintenance::lifecycle::origin::PAYLOAD_NAME;
use std::fs::File;

pub(in crate::storage::maintenance::collection::candidate::artifact::select) struct Handles {
    pub(super) directory: RootedDirectory,
    pub(super) payload: std::io::Result<File>,
}

impl CandidateLeaf {
    pub(in crate::storage::maintenance::collection::candidate::artifact::select) fn open(
        &self,
        slot: &ArtifactSlot,
    ) -> Result<Handles, CandidateError> {
        let directory = if self.source_kind == 0 {
            let name = encode_key(&self.key);
            slot.root
                .open_directory_readonly(&name[..2])
                .and_then(|prefix| prefix.open_directory_readonly(&name))
        } else {
            slot.root.open_directory_readonly(&self.source_name)
        }
        .map_err(io)?;
        let payload = directory.open_readonly_file(PAYLOAD_NAME);
        Ok(Handles { directory, payload })
    }
}
