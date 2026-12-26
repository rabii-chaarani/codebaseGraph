use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::step::WriteStep;

mod operations;
mod slot;

pub(in crate::storage::maintenance::lifecycle::workspace_gate) struct WriteQueue {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) steps: [Option<WriteStep>; 8],
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) count: usize,
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) bytes: ReservedBytes,
}
