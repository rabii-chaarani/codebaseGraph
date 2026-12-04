use super::{WatchChangeBatch, MAX_PENDING_PATHS, MAX_PENDING_PATH_BYTES};

impl WatchChangeBatch {
    pub(crate) fn extend_paths(&mut self, paths: impl IntoIterator<Item = String>) {
        if self.full_rescan {
            return;
        }
        for path in paths {
            if self.paths.contains(&path) {
                continue;
            }
            let next_bytes = self.path_bytes.saturating_add(path.len());
            if self.paths.len() >= MAX_PENDING_PATHS || next_bytes > MAX_PENDING_PATH_BYTES {
                self.mark_overflow();
                return;
            }
            self.path_bytes = next_bytes;
            self.paths.insert(path);
        }
    }

    pub(in crate::api::refresh) fn mark_overflow(&mut self) {
        self.mark_full_rescan();
        self.overflow_count = self.overflow_count.saturating_add(1);
    }

    pub(in crate::api::refresh) fn mark_full_rescan(&mut self) {
        self.paths.clear();
        self.path_bytes = 0;
        self.full_rescan = true;
    }
}
