use super::binding::WorkspaceBinding;
use crate::storage::locks::{FileIdentity, LockedFile};
use std::path::PathBuf;

mod control;
mod discover;
mod gate;
mod retention;
mod snapshot;

pub(crate) use retention::workspace_retention_required;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct WorkspaceStartupBinding {
    pub(in super::super) root: PathBuf,
    pub(in super::super) gate: PathBuf,
    pub(in super::super) scope: WorkspaceBinding,
    pub(in super::super) scope_file: FileIdentity,
}

pub(crate) struct WorkspaceStartupGuard {
    gate: LockedFile,
    binding: WorkspaceStartupBinding,
    _same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
