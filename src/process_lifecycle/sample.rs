use super::*;
impl Supervision {
    pub(super) fn sample(&mut self, pid: u32, spec: &SpawnSpec) {
        if let Ok(rss) = crate::db_writer::sample_process_rss(pid) {
            let parent_rss = spec
                .parent_rss_pid
                .and_then(|pid| crate::db_writer::sample_process_rss(pid).ok())
                .unwrap_or(0);
            let observed = rss.saturating_add(parent_rss);
            self.high_water = self.high_water.max(observed);
        }
    }
}
