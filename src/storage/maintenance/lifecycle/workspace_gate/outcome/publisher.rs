use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::WorkspaceRootOutcome;

pub(in crate::storage::maintenance::lifecycle::workspace_gate) type Publisher<'a> =
    dyn FnMut(&WorkspaceRootOutcome<'_>, &mut MutationGrant) -> Result<(), FixedControlError> + 'a;
