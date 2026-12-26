mod auto_backend;
mod dispatch;
mod manual;
mod observation;
mod preparation;

pub(crate) use manual::run_refresh_watch;

struct BoundRefreshWatchObserver<'a, O> {
    observer: &'a mut O,
    backend: &'a str,
}
