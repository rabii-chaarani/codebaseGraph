use super::TerminalScopeFrame;
use crate::storage::maintenance::lifecycle::controls::WorkspaceParentRecord;

pub(super) fn matches(
    barrier: &TerminalScopeFrame,
    frame: &TerminalScopeFrame,
    parent: &WorkspaceParentRecord,
) -> bool {
    barrier.scope == parent.scope
        && barrier.scope_file() == Some(parent.scope_file)
        && barrier.scope.parent_record.is_none()
        && barrier.scope.parent_root == frame.scope.parent_root
        && barrier.scope.parent_nonce == frame.scope.parent_nonce
}
