use super::super::super::outcome::publisher::Publisher;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::errors::fixed_invalid;
use super::super::super::outcome::WorkspaceRemovalProgress;
use super::super::subject::Subject;
use super::{completion, retire, Effects};

impl Effects<'_> {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate::advance) fn run(
        &mut self,
        subject: &Subject<'_>,
        grant: &mut MutationGrant,
        done: &mut Publisher<'_>,
    ) -> Result<WorkspaceRemovalProgress, FixedControlError> {
        *self.usable = false;
        let recovery_end = self.transport.recovery_end;
        let recovery = recovery_end * 2;
        if recovery > self.effect_entries {
            return Err(fixed_invalid());
        }
        self.controls
            .replay(self.transport, 0..recovery_end, grant)?;
        let mut left = self.effect_entries - recovery;
        let removed = if let Some(root) = subject.root {
            let Some(removed) = retire::root(root, subject, self.guards, &mut left, grant)? else {
                return Ok(WorkspaceRemovalProgress::Pending);
            };
            Some(removed)
        } else {
            None
        };
        completion::publish(self, subject.spec, removed.as_ref(), left, grant, done)
    }
}
