use std::fs::File;
use std::path::PathBuf;

pub(in crate::storage::maintenance_workspace_gate) struct Paths {
    pub(in crate::storage::maintenance_workspace_gate) root: PathBuf,
    pub(in crate::storage::maintenance_workspace_gate) parent: PathBuf,
    pub(in crate::storage::maintenance_workspace_gate) parent_root: PathBuf,
    pub(in crate::storage::maintenance_workspace_gate) gate: PathBuf,
}

pub(in crate::storage::maintenance_workspace_gate) struct Pins {
    pub(in crate::storage::maintenance_workspace_gate) _root_pin: Option<File>,
    pub(in crate::storage::maintenance_workspace_gate) _parent_pin: File,
}
