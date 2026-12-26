//! Refresh entry points shared by embedded clients and the repository service.

mod batch;
mod config;
mod destination;
mod execution;
mod filter;
mod leader;
mod native;
mod owner;
mod poll;
mod retry;
mod schedule;
mod service;
mod snapshot;
mod state;
mod status;
mod supervisor;
mod watch;

pub(crate) use config::{RefreshConfigOverrides, RefreshServiceConfig};
pub(crate) use owner::{start_refresh_service_with_maintenance, RefreshRuntime};
pub(crate) use state::{RefreshCancellation, RefreshState};
pub(crate) use watch::run_refresh_watch;

#[cfg(test)]
pub(crate) use {
    batch::WatchChangeBatch,
    filter::WatchEventFilter,
    native::message::WatchMessage,
    native_batch_tests::{apply_watch_message, collect_watch_batch, probe_native_watcher},
    poll::collect_poll_batch,
    snapshot::{watch_file_snapshot, watch_snapshot_diff},
};

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "refresh/tests/native_batch.rs"]
mod native_batch_tests;
