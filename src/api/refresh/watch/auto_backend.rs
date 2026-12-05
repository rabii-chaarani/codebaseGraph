use crate::api::contracts::RefreshBackend;
use crate::api::contracts::RefreshWatchObserver;
use crate::api::refresh::native::resources::NativeWatchResources;

pub(super) fn start_manual_native(
    backend: RefreshBackend,
    start: impl FnOnce() -> Result<NativeWatchResources, String>,
    observer: &mut impl RefreshWatchObserver,
) -> Result<Option<NativeWatchResources>, String> {
    if backend == RefreshBackend::Poll {
        return Ok(None);
    }
    let mut resources = match start() {
        Ok(resources) => resources,
        Err(_) if backend == RefreshBackend::Auto => {
            observer.on_fallback("poll", "watcher_start_failed")?;
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    if backend == RefreshBackend::Auto {
        if let Some(reason) = resources.probe()? {
            drop(resources);
            observer.on_fallback("poll", &reason)?;
            return Ok(None);
        }
    }
    Ok(Some(resources))
}
