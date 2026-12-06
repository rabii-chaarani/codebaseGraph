use super::TerminalScopeFrame;
use crate::storage::maintenance_controls::WorkspaceParentRecord;

pub(super) fn matches(
    barrier: &TerminalScopeFrame,
    frame: &TerminalScopeFrame,
    parent: &WorkspaceParentRecord,
) -> bool {
    barrier.scope == parent.scope
        && barrier.stamps[0].map(|stamp| stamp.identity()) == Some(parent.scope_file)
        && barrier.scope.parent_record.is_none()
        && barrier.scope.parent_root == frame.scope.parent_root
        && barrier.scope.parent_nonce == frame.scope.parent_nonce
}
