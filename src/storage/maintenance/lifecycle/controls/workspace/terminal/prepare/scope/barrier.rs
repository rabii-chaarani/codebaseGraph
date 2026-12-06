use super::super::super::invalid;
use super::super::{FixedControlError, Path, TerminalScopeFrame};
use crate::storage::locks::FixedControlScratch;

mod record;
mod scope;

pub(in super::super) fn prepare(
    root: &Path,
    frame: &TerminalScopeFrame,
    scratch: &mut FixedControlScratch,
) -> Result<Option<TerminalScopeFrame>, FixedControlError> {
    let Some(expected) = frame.scope.parent_record else {
        return Ok(None);
    };
    let parent = record::read(root, frame.parent_record_path(), expected, scratch)?;
    let barrier = TerminalScopeFrame::prepare(&parent.root, scratch)?;
    if !scope::matches(&barrier, frame, &parent) {
        return Err(invalid("parent_scope"));
    }
    Ok(Some(barrier))
}
