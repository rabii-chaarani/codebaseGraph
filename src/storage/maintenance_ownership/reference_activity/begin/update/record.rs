use crate::error::NativeError;

use super::super::super::super::{invalid, ReferenceEpoch};
use super::super::super::ArtifactRootProducerBinding;
use super::{ReferenceActivity, ReferenceDomain};

mod outcome;

pub(super) use outcome::{outcome, uncovered};

pub(super) fn domain_mismatch(
    epoch: &ReferenceEpoch,
    expected: Option<&ReferenceDomain>,
) -> Result<bool, NativeError> {
    match expected {
        Some(domain) => Ok(!domain.revalidate()? || epoch.record.scope != domain.scope),
        None => Ok(false),
    }
}

pub(super) fn advance(epoch: &mut ReferenceEpoch, mismatch: bool) -> Result<(), NativeError> {
    epoch.record.counter = epoch
        .record
        .counter
        .checked_add(1)
        .ok_or_else(|| invalid("reference_epoch_exhausted"))?;
    if mismatch {
        epoch.record.covered = false;
    }
    Ok(())
}
