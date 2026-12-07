use super::super::super::super::super::invalid;
use super::{FixedControlError, RootedDirectory, SealedSlot};

pub(super) fn check(sealed: &SealedSlot, root: &RootedDirectory) -> Result<(), FixedControlError> {
    if sealed.seal.root_identity() != root.identity()
        || sealed.seal.source_context() != sealed.original.context_digest()
    {
        return Err(invalid());
    }
    Ok(())
}
