use super::{FixedControlError, MutationGrant};
use crate::storage::locks::{FixedControlScratch, FixedLockedFile};
use crate::storage::maintenance_controls::TerminalScopeFrame;

pub(in super::super) struct FrameLocks {
    // Fields drop in this order, reversing acquisition on the scope.
    _selector: FixedLockedFile,
    _writers: FixedLockedFile,
    _owner: FixedLockedFile,
}

pub(in super::super) fn frame(
    scope: &TerminalScopeFrame,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<FrameLocks, FixedControlError> {
    let owner = scope.lock(1, scratch, grant)?;
    let writers = scope.lock(2, scratch, grant)?;
    let selector = scope.lock(4, scratch, grant)?;
    Ok(FrameLocks {
        _selector: selector,
        _writers: writers,
        _owner: owner,
    })
}
