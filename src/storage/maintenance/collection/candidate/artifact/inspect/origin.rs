mod receipt;

use super::super::super::{CandidateError, CleanupMemory};
use super::{schema, File, OriginValidation, RootedDirectory};
use crate::storage::maintenance::lifecycle::origin::OriginFacts;

pub(in crate::storage::maintenance::collection::candidate::artifact) fn validate_origin(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    payload: &File,
    key: [u8; 32],
    memory: &CleanupMemory,
    mode: OriginValidation<'_>,
) -> Result<Option<(OriginFacts, [u8; 32])>, CandidateError> {
    let Some((digest, stamp)) = receipt::capture(directory)? else {
        return Ok(None);
    };
    let observation = schema::observe(root, directory, payload, key, memory, &mode)?;
    let receipt = receipt::reopen(directory, stamp)?;
    schema::qualify(observation, receipt, stamp, payload, &mode)
        .map(|facts| facts.map(|origin| (origin, digest)))
}
