use super::Witnesses;
use crate::storage::maintenance::legacy::association::{
    validation_error, CleanupMemory, ValidationIssue,
};

mod stream;

pub(super) fn replay(
    held: &Witnesses<'_>,
    memory: &CleanupMemory,
    emit: &mut super::Emit<'_>,
) -> Result<(), ValidationIssue> {
    let mut stream = stream::Stream::default();
    held.certificates
        .replay(memory, &mut |certificate| {
            stream.advance(held, certificate, emit)
        })
        .map_err(validation_error)?;
    if stream.chain != held.certificate || stream.count != held.cache_count {
        return Err(ValidationIssue::Schema);
    }
    Ok(())
}
