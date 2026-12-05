use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MemoryBox;

use super::super::prepared::PreparedWorkspaceRemoval;

pub(in crate::storage::maintenance_workspace_gate::prepare) type PreparedRemoval =
    Result<MemoryBox<PreparedWorkspaceRemoval>, FixedControlError>;
