use super::super::super::super::{evidence, CandidateError, CleanupMemory};
use super::super::{File, OriginValidation, RootedDirectory};
use crate::storage::maintenance::lifecycle::origin::{self, OriginObservation};

pub(in crate::storage::maintenance::collection::candidate::artifact::inspect) fn observe(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    payload: &File,
    key: [u8; 32],
    memory: &CleanupMemory,
    mode: &OriginValidation<'_>,
) -> Result<OriginObservation, CandidateError> {
    if mode.detached {
        origin::observe_detached_artifact_origin(root, directory, payload, key, memory, mode.cancel)
    } else {
        origin::observe_artifact_origin_checked(root, directory, payload, key, memory, mode.cancel)
    }
    .map_err(|error| {
        if (mode.cancel)() {
            CandidateError::Cancelled
        } else {
            evidence(error)
        }
    })
}
