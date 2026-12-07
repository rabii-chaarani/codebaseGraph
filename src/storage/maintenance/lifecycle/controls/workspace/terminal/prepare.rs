use super::{frame::TerminalScopeFrame, trace, FixedControlError, PreparedTerminalWorkspace};
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use std::path::Path;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

mod budget;
mod scope;

/// Initialize the charged allocation after all fallible preparation completes.
#[inline(never)]
pub(crate) fn prepare_terminal_workspace_boxed(
    root: &Path,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTerminalWorkspace>, FixedControlError> {
    let mut prepared = MemoryBox::<PreparedTerminalWorkspace>::new_uninit(memory)
        .map_err(FixedControlError::Resource)?;
    let reservation = budget::reserve(root, domain, memory)?;
    let mut scratch = budget::scratch(memory)?;
    let frame = TerminalScopeFrame::prepare(root, &mut scratch)
        .inspect_err(|error| trace("frame", error))?;
    let epoch = scope::epoch::prepare(domain, memory, &frame.scope)?;
    let barrier = scope::barrier::prepare(root, &frame, &mut scratch)?;
    let gate = scope::gate::prepare(domain, &frame, barrier.as_ref(), &mut scratch)?;
    let target = prepared.as_mut_ptr();
    // SAFETY: The charged allocation has this exact layout and is uniquely
    // owned. All fields are moved exactly once without a fallible operation
    // or callback after the first write.
    unsafe {
        std::ptr::addr_of_mut!((*target).frame).write(frame);
        std::ptr::addr_of_mut!((*target).barrier).write(barrier);
        std::ptr::addr_of_mut!((*target).gate).write(gate.path);
        std::ptr::addr_of_mut!((*target).gate_stamp).write(gate.stamp);
        std::ptr::addr_of_mut!((*target).epoch).write(epoch);
        std::ptr::addr_of_mut!((*target).scratch).write(scratch);
        std::ptr::addr_of_mut!((*target)._memory).write(reservation);
        Ok(prepared.assume_init())
    }
}

/// Prepare only genuine registered, durably terminal roots. A persisted external
/// phase-parent association requires its OWN terminal run proof. External
/// barrier identity is fixed by the real owner closure, never nested Empty.
#[cfg(test)]
#[inline(never)]
pub(crate) fn prepare_terminal_workspace(
    root: &Path,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<PreparedTerminalWorkspace, FixedControlError> {
    prepare_terminal_workspace_boxed(root, domain, memory).map(MemoryBox::into_inner)
}
