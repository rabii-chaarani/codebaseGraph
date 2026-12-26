use std::ops::Range;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::transport::Transport;
use super::ParentControls;

impl ParentControls {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) fn replay(
        &self,
        transport: &mut Transport,
        writes: Range<usize>,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        transport.run(
            &self.root,
            self.selector.file(),
            writes.start,
            writes.end,
            grant,
        )
    }
}
