use crate::storage::maintenance::lifecycle::controls::ControlFailure;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum WorkspacePhase {
    Building = 0,
    NeedsRecovery = 1,
    OwnerTerminal = 2,
    Closing = 3,
    Quiescent = 4,
    Retiring = 5,
    Removing = 6,
}

impl WorkspacePhase {
    pub(in crate::storage::maintenance::lifecycle::controls) fn is_active(self) -> bool {
        matches!(self, Self::Building | Self::NeedsRecovery)
    }
}

pub(super) fn decode(value: u8) -> Result<WorkspacePhase, ControlFailure> {
    match value {
        0 => Ok(WorkspacePhase::Building),
        1 => Ok(WorkspacePhase::NeedsRecovery),
        2 => Ok(WorkspacePhase::OwnerTerminal),
        3 => Ok(WorkspacePhase::Closing),
        4 => Ok(WorkspacePhase::Quiescent),
        5 => Ok(WorkspacePhase::Retiring),
        6 => Ok(WorkspacePhase::Removing),
        _ => Err(ControlFailure::Version),
    }
}
