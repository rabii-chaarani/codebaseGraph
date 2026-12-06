use super::super::barrier::TerminalBarrierDirectory;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::controls::WorkspaceBinding;
use std::fs::File;
use std::path::Path;

mod coordination;
mod observe;
mod scope;
mod validate;

pub(super) use observe::observe;

pub(super) struct ObservedNamespace<'a> {
    pub(super) scope: WorkspaceBinding,
    pub(super) directory: RootedDirectory,
    pub(super) barrier_directory: Option<TerminalBarrierDirectory>,
    pub(super) parent: &'a Path,
    _scope_file: File,
}
