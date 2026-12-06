use super::frame::TerminalScopeFrame;
use crate::storage::locks::RootedDirectory;

/// Scoped authority exists only while actual gate, owner, writer and selector
/// locks remain held. The lease is tied to the callback that borrows them.
pub(crate) struct TerminalWorkspaceLease<'a> {
    pub(super) directory: &'a RootedDirectory,
    pub(super) frame: &'a TerminalScopeFrame,
}
