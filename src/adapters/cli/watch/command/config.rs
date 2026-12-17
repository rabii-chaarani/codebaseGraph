use super::*;
pub(super) fn build(options: &WatchOptions) -> RefreshWatchConfig {
    let backend = match options.backend {
        WatchBackend::Auto => RefreshBackend::Auto,
        WatchBackend::Native => RefreshBackend::Native,
        WatchBackend::Poll => RefreshBackend::Poll,
    };
    RefreshWatchConfig {
        backend,
        loop_config: RefreshLoopConfig {
            poll_interval: Duration::from_millis(options.poll_ms),
            debounce: Duration::from_millis(options.debounce_ms),
            max_wait: Duration::from_secs(5).max(Duration::from_millis(
                options.debounce_ms.saturating_mul(10),
            )),
            max_iterations: options.max_iterations,
        },
        once: options.once,
    }
}
