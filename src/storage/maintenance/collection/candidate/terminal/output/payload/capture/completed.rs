use super::super::super::receipt::decode;
use super::super::Facts;
use super::{CandidateError, Snapshot};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::collection::candidate::evidence;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;

pub(super) fn origin(
    receipt: &Snapshot<'_>,
    facts: &Facts,
    held: bool,
    memory: &CleanupMemory,
) -> Result<WorkspaceOriginFacts, CandidateError> {
    let origin = receipt.origin;
    if held && !origin.directory && !origin.fifo {
        return decode(
            receipt.prefix,
            receipt.stamp.identity(),
            Some((facts.length, facts.digest)),
            memory,
        )
        .map_err(evidence);
    }
    Ok(origin)
}
