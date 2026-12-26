use super::super::{WorkspaceDisposition, WorkspacePhase};
use super::ControlFailure;

pub(super) fn validate(
    phase: WorkspacePhase,
    disposition: WorkspaceDisposition,
    registered: u64,
    closed: u64,
) -> Result<(), ControlFailure> {
    let active = phase.is_active();
    if closed > registered || active != (disposition == WorkspaceDisposition::None) {
        return Err(ControlFailure::Sequence);
    }
    Ok(())
}
