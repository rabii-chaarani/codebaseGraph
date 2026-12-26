use super::events::WatchDelta;
use super::WatchChangeBatch;

impl WatchChangeBatch {
    pub(in crate::api::refresh) fn apply_delta(&mut self, delta: WatchDelta) {
        self.event_count = self.event_count.saturating_add(delta.event_count);
        self.filtered_event_count = self
            .filtered_event_count
            .saturating_add(delta.filtered_count);
        self.configuration_changed |= delta.configuration_changed;
        self.extend_paths(delta.paths);
        if delta.full_rescan {
            self.mark_full_rescan();
        }
    }

    pub(in crate::api::refresh) fn has_changes(&self) -> bool {
        self.full_rescan || !self.paths.is_empty()
    }

    pub(in crate::api::refresh) fn merge(&mut self, other: &Self) {
        let was_full_rescan = self.full_rescan;
        self.event_count = self.event_count.saturating_add(other.event_count);
        self.configuration_changed |= other.configuration_changed;
        self.overflow_count = self.overflow_count.saturating_add(other.overflow_count);
        self.filtered_event_count = self
            .filtered_event_count
            .saturating_add(other.filtered_event_count);
        if was_full_rescan {
            return;
        }
        if other.full_rescan {
            self.mark_full_rescan();
            return;
        }
        self.extend_paths(other.paths.iter().cloned());
    }
}

pub(in crate::api::refresh) fn reconciliation_batch() -> WatchChangeBatch {
    WatchChangeBatch {
        full_rescan: true,
        ..WatchChangeBatch::default()
    }
}
