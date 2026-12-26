use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;

use super::super::prepared::PreparedWorkspaceRemoval;

pub(in crate::storage::maintenance::lifecycle::workspace_gate::prepare) type PreparedRemoval =
    Result<MemoryBox<PreparedWorkspaceRemoval>, FixedControlError>;
