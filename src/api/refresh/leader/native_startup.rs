use super::model::LeaderWatch;
use crate::api::refresh::native::listener::registration::start_native_watcher;
use std::sync::Arc;

impl LeaderWatch<'_> {
    pub(super) fn start_native(&self, allow_fallback: bool) -> Result<(), String> {
        let on_change = self.service.state.change_callback();
        let mut native = match start_native_watcher(Arc::clone(self.filter), on_change) {
            Ok(native) => native,
            Err(error) if allow_fallback => return self.start_poll(Some(error)),
            Err(error) => return Err(error),
        };
        // A forced native watcher still probes. An undelivered probe only
        // triggers a backend switch when backend selection is automatic.
        if let Some(reason) = native.probe()?.filter(|_| allow_fallback) {
            drop(native);
            return self.start_poll(Some(reason));
        }
        self.service.state.set_backend("native");
        self.reconcile_at_startup("native")?;
        match self.watch_native(native) {
            Err(error) if allow_fallback && !error.contains("configuration changed") => {
                self.service.state.set_error("poll", error);
                self.watch_poll()
            }
            result => result,
        }
    }
}
