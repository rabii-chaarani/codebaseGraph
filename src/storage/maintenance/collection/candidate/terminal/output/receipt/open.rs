use super::Receipt;
use crate::storage::locks::{FixedControlKind, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::candidate::{admission, io, CandidateError};

impl Receipt {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn open(
        registry: &RootedDirectory,
        name: &[u8; 64],
    ) -> Result<Self, CandidateError> {
        let file = registry.open_readonly_file(name).map_err(io)?;
        let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).map_err(admission)?;
        Ok(Self { file, stamp })
    }
}
