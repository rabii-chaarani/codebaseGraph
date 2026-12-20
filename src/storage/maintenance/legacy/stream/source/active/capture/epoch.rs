use crate::storage::maintenance::lifecycle::ownership::{
    expected_reference_current, ReferenceDomain, ReferenceEpoch,
};
use crate::storage::{
    locks::{FixedControlError, FixedControlProblem},
    maintenance::collection::budget::CleanupMemory,
};
use sha2::{Digest, Sha256};

pub(super) fn require_current(
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if !expected_reference_current(domain, expected, memory)? {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}

pub(super) fn fingerprint(expected: &ReferenceEpoch) -> [u8; 32] {
    let mut image = [0; 512];
    expected.encode_checkpoint(&mut image);
    Sha256::digest(image).into()
}
