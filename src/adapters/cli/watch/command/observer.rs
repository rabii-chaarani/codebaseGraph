use super::*;
impl<W: Write> RefreshWatchObserver for CliRefreshObserver<'_, W> {
    fn on_success(
        &mut self,
        backend: Option<&str>,
        summary: &RefreshWatchSummary,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String> {
        write_watch_event(
            self.stdout,
            "refreshed",
            backend,
            event_count,
            changed_paths,
            summary,
        )
    }

    fn on_error(
        &mut self,
        backend: &str,
        error: &str,
        retrying: bool,
        _event_count: usize,
        _changed_paths: usize,
    ) -> Result<(), String> {
        write_watch_status(
            self.stdout,
            if retrying { "retrying" } else { "error" },
            backend,
            Some(&error_reason(error)),
        )
    }

    fn on_fallback(&mut self, backend: &str, reason: &str) -> Result<(), String> {
        write_watch_status(self.stdout, "fallback", backend, Some(reason))
    }
}
