use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};

use super::{ReferenceDomain, ReferenceEpoch};

pub(super) fn domain(domain: &ReferenceDomain, expected: &ReferenceEpoch) -> Result<(), Error> {
    if domain.scope != expected.record.scope
        || domain.artifact_identity != Some(expected.record.root)
        || domain.use_identity != Some(expected.record.use_lock)
    {
        return Err(Error::Invalid(Problem::InvalidRecord));
    }
    Ok(())
}
