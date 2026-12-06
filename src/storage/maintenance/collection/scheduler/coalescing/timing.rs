use std::time::Duration;

use super::super::{AttemptOutcome, Trigger};
use super::MaintenanceScheduler;

impl MaintenanceScheduler {
    pub(in crate::storage::maintenance::collection::scheduler) fn new(interval: Duration) -> Self {
        Self {
            interval,
            next_due: Duration::ZERO,
            pending: Trigger::Startup as u8,
            sequence: 0,
        }
    }
    pub(in crate::storage::maintenance::collection::scheduler) fn request(
        &mut self,
        trigger: Trigger,
    ) {
        self.pending |= trigger as u8;
        self.sequence = self.sequence.saturating_add(1);
    }
    pub(in crate::storage::maintenance::collection::scheduler) fn begin(
        &mut self,
        now: Duration,
    ) -> Option<(u8, u64)> {
        if now < self.next_due {
            return None;
        }
        let triggers = std::mem::take(&mut self.pending);
        self.next_due = now.saturating_add(self.interval);
        Some((triggers, self.sequence))
    }
    pub(in crate::storage::maintenance::collection::scheduler) fn complete(
        &mut self,
        now: Duration,
        outcome: AttemptOutcome,
    ) {
        // Cooldown starts after actual work/disposal, not after preparation start.
        self.next_due = now.saturating_add(self.interval);
        if outcome != AttemptOutcome::Complete {
            self.pending |= Trigger::Continuation as u8;
        }
    }
}
