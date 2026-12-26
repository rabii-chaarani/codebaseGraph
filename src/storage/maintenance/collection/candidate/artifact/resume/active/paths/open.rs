use super::super::super::super::address::source_directory;
use super::Handles;
use crate::storage::maintenance::collection::candidate::artifact::resume::state::Resume;
use crate::storage::maintenance::collection::candidate::CandidateError;
use crate::storage::maintenance::collection::journal::RetirementStage;
use crate::storage::maintenance::lifecycle::origin::PAYLOAD_NAME;

impl Handles {
    pub(in crate::storage::maintenance::collection::candidate::artifact::resume::active) fn open(
        resumed: &Resume<'_>,
    ) -> Result<Option<Self>, CandidateError> {
        let directory = match source_directory(&resumed.slot.root, &resumed.leaf) {
            Ok(directory) => directory,
            Err(CandidateError::Io(std::io::ErrorKind::NotFound))
                if resumed.leaf.stage == RetirementStage::PayloadGone =>
            {
                return Ok(None)
            }
            Err(error) => return Err(error),
        };
        if directory.identity() != resumed.leaf.directory {
            return Err(CandidateError::Stale);
        }
        let private = resumed
            .slot
            .root
            .open_readonly_file(&resumed.leaf.tombstone());
        let public = directory.open_readonly_file(PAYLOAD_NAME);
        Ok(Some(Self {
            directory,
            private,
            public,
        }))
    }
}
