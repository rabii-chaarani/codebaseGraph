use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::RecoveryStep;

use super::super::super::queue::WriteQueue;
use super::Selected;

impl Selected<'_> {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport::prepare) fn stage(
        &self,
        queue: &mut WriteQueue,
        incarnation: &[u8; 32],
    ) -> Result<(), FixedControlError> {
        match self.recovery {
            RecoveryStep::RewriteIntendedSlot(_) => {
                queue.push(1 + self.fact.active, 0, self.slot)?;
                queue.push_commit(incarnation, self.fact)?;
            }
            RecoveryStep::CommitIntendedSlot(_) => queue.push_commit(incarnation, self.fact)?,
            _ => {}
        }
        Ok(())
    }
}
