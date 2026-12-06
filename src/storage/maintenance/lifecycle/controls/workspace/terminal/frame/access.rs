use super::{Entry, TerminalScopeFrame};
use crate::storage::locks::FileIdentity;
use std::path::Path;

impl TerminalScopeFrame {
    pub(in super::super) fn parent_record_path(&self) -> &Path {
        self.files.path(Entry::Parent)
    }

    pub(in super::super) fn scope_file(&self) -> Option<FileIdentity> {
        self.files.identity(Entry::Scope)
    }
}
