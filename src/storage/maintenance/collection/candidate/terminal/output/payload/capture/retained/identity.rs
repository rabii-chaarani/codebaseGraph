use super::{CandidateError, File};
use crate::storage::locks::{created_file_nonce, file_identity};
use crate::storage::maintenance::collection::candidate::{evidence, io};
use crate::storage::maintenance::lifecycle::controls::WorkspaceOutputBinding;

pub(super) fn matches(
    file: &File,
    binding: &WorkspaceOutputBinding,
) -> Result<bool, CandidateError> {
    Ok(file_identity(file).map_err(evidence)? == binding.output
        && created_file_nonce(file).map_err(io)? == Some(binding.operation))
}
