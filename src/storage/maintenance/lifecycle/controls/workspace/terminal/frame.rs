use std::fs::File;
use std::path::PathBuf;
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceBinding,
    crate::storage::maintenance::lifecycle::controls::WorkspaceControl,
};

mod access;
mod apply;
mod barrier;
mod files;
mod prepare;

use files::Entry;

/// Snapshot of a terminal workspace. Its directory and barrier handles keep
/// the observed incarnations pinned through any later recheck and apply.
pub(super) struct TerminalScopeFrame {
    pub(super) root: PathBuf,
    parent: PathBuf,
    pub(super) scope: WorkspaceBinding,
    pub(super) control: WorkspaceControl,
    files: files::FrameFiles,
    barrier_directory: Option<barrier::TerminalBarrierDirectory>,
    _pin: File,
}
