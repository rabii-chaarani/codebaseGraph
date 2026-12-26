use super::{frame::TerminalScopeFrame, PreparedTerminalWorkspace, TerminalWorkspaceLease};

mod access;
mod metadata;
mod origin;
mod removal;

pub(crate) use removal::WorkspaceRemovalScope;
