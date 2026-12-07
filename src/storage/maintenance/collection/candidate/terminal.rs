mod address;
mod children;
pub(super) mod output;
pub(super) mod path;
mod scope;
mod select;

pub(in crate::storage::maintenance::collection::candidate) use address::terminal_work_address;
#[cfg(all(test, target_os = "macos"))]
pub(in crate::storage::maintenance::collection::candidate) use children::workspace_has_child_receipts;
pub(in crate::storage::maintenance::collection::candidate) use select::prepare_terminal_candidate;
