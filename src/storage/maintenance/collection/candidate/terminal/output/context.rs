use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope;

pub(super) struct Context<'a> {
    pub(super) root: &'a RootedDirectory,
    pub(super) registry: &'a RootedDirectory,
    pub(super) scope: WorkspaceOriginScope,
    pub(super) memory: &'a CleanupMemory,
    pub(super) cancel: &'a dyn Fn() -> bool,
}
