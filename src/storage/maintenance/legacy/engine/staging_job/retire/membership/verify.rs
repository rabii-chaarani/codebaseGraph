mod scope;

use super::super::super::super::{stream, FixedControlError, RootedDirectory};
use super::super::super::continuation::Continuation;
use super::super::super::errors::staging_error;
use super::super::SealedSlot;
use super::{sequence, staging::ReplayStagingCertificates};

/// Revalidate the complete immutable set before a private stream can mint leaf membership.
pub(in crate::storage::maintenance::legacy::engine::staging_job::retire) fn open<'slot>(
    context: &Continuation<'slot>,
    sealed: &'slot SealedSlot,
    root: &RootedDirectory,
) -> Result<stream::LegacyStreamReplay<'slot>, FixedControlError> {
    let replay = stream::LegacyStreamReplay::new(
        &sealed.slot.bound.metadata,
        &sealed.original,
        sealed.original.context_digest(),
        context.memory,
    )?;
    let _floor = context
        .memory
        .reserve(16384)
        .map_err(FixedControlError::Resource)?;
    scope::check(sealed, root)?;
    let mut sequence = sequence::Sequence::new(sealed.seal.source_context(), root.identity());
    replay
        .replay(&mut |event| sequence.observe(event, context.cancel))
        .map_err(staging_error)?;
    sequence.verify(&sealed.seal)?;
    Ok(replay)
}
