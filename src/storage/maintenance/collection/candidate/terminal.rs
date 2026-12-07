mod address;
mod children;
mod path;
mod select;

pub(in crate::storage::maintenance::collection::candidate) use address::terminal_work_address;
pub(in crate::storage::maintenance::collection::candidate) use children::workspace_has_child_receipts;
pub(in crate::storage::maintenance::collection::candidate) use path::{
    find_workspace_parent, workspace_parent, WorkspaceParentPath,
};
pub(in crate::storage::maintenance::collection::candidate) use select::prepare_terminal_candidate;
