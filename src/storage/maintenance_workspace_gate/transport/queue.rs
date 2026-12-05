use crate::storage::maintenance_budget::ReservedBytes;

use super::step::WriteStep;

mod operations;
mod slot;

pub(in crate::storage::maintenance_workspace_gate) struct WriteQueue {
    pub(in crate::storage::maintenance_workspace_gate) steps: [Option<WriteStep>; 8],
    pub(in crate::storage::maintenance_workspace_gate) count: usize,
    pub(in crate::storage::maintenance_workspace_gate) bytes: ReservedBytes,
}
