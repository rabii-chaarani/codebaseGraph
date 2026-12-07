use super::super::super::{io, RootedDirectory};
use super::{encode_key, temp_address, CandidateError};

pub(in crate::storage::maintenance::collection::candidate::artifact) fn source_directory(
    root: &RootedDirectory,
    leaf: &crate::storage::maintenance::collection::journal::RetirementLeaf,
) -> Result<RootedDirectory, CandidateError> {
    if leaf.source_kind == 1 {
        if temp_address(&leaf.source_name).is_none_or(|address| address.0[..32] != leaf.key) {
            return Err(CandidateError::InvalidEvidence);
        }
        root.open_directory_readonly(&leaf.source_name).map_err(io)
    } else {
        let name = encode_key(&leaf.key);
        root.open_directory_readonly(&name[..2])
            .and_then(|prefix| prefix.open_directory_readonly(&name))
            .map_err(io)
    }
}
