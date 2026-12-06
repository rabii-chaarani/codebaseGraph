use super::super::super::invalid;
use super::super::{FixedControlError, ReferenceDomain, TerminalScopeFrame};
use crate::storage::locks::{
    open_fixed_control, FixedControlKind, FixedControlScratch, FixedFileStamp,
};
use std::path::PathBuf;

pub(in super::super) struct Gate {
    pub(in super::super) path: PathBuf,
    pub(in super::super) stamp: FixedFileStamp,
}

pub(in super::super) fn prepare(
    domain: &ReferenceDomain,
    frame: &TerminalScopeFrame,
    barrier: Option<&TerminalScopeFrame>,
    scratch: &mut FixedControlScratch,
) -> Result<Gate, FixedControlError> {
    let path = domain.workspace_startup_path();
    let file = open_fixed_control(&path, FixedControlKind::File, false, scratch)?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File)?;
    if stamp.identity() != frame.scope.startup_gate
        || barrier.is_some_and(|parent| parent.scope.startup_gate != frame.scope.startup_gate)
    {
        return Err(invalid("startup_gate"));
    }
    Ok(Gate { path, stamp })
}
