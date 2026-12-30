mod errors;
mod progress;
mod snapshot;

#[cfg(test)]
#[path = "tests/status_contract.rs"]
mod tests;

use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug)]
pub(crate) struct RefreshStatusMetrics<'a> {
    pub(super) backend: &'a str,
    pub(super) event_count: usize,
    pub(super) changed_paths: usize,
    pub(super) rebuilt: usize,
    pub(super) deleted: usize,
    pub(super) database_written: bool,
    pub(super) syntax_published: bool,
    pub(super) overflow_count: usize,
    pub(super) filtered_event_count: usize,
    pub(super) phase_high_water_marks: &'a BTreeMap<String, u64>,
    pub(super) spill_bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct RefreshStatus {
    pub(crate) enabled: bool,
    /// Whether the refresh task is still running and able to make progress.
    ///
    /// This is deliberately separate from `enabled`: a configured service can
    /// remain enabled after its owned task has stopped.
    pub(crate) task_alive: bool,
    /// Supervised task state.  The values are part of the structured status
    /// contract: starting, running, retrying, blocked, stopped, standby, and
    /// disabled.
    pub(crate) state: String,
    pub(crate) role: String,
    pub(crate) leader_pid: Option<u32>,
    pub(crate) worker_pid: Option<u32>,
    pub(crate) backend: String,
    /// The source root selected by the refresh runtime, when resolution has
    /// completed.  This is kept separate from the storage paths so clients
    /// can diagnose split repository identity.
    pub(crate) effective_root: Option<PathBuf>,
    pub(crate) refreshing: bool,
    pub(crate) pending: bool,
    pub(crate) last_refresh_unix_ms: Option<u128>,
    pub(crate) last_successful_reconciliation_unix_ms: Option<u128>,
    pub(crate) oldest_pending_unix_ms: Option<u128>,
    pub(crate) next_retry_unix_ms: Option<u128>,
    pub(crate) reconcile_interval_ms: u64,
    /// Monotonic input epoch and the latest epoch acknowledged by a
    /// successful reconciliation.  A success may acknowledge only the epoch
    /// captured when its attempt began, preserving edits received while it
    /// was running.
    pub(crate) dirty_epoch: u64,
    pub(crate) reconciled_epoch: u64,
    pub(crate) last_error: Option<String>,
    pub(crate) last_error_count: usize,
    pub(crate) last_retry_unix_ms: Option<u128>,
    #[serde(flatten)]
    build: RefreshBuildStatus,
    pub(super) execution_settings: RefreshExecutionSettings,
    /// Epoch captured by the currently running reconciliation.  This is an
    /// implementation detail and is intentionally omitted from JSON status.
    #[serde(skip)]
    refreshing_epoch: u64,
    #[serde(skip)]
    blocked_retry_count: u32,
}

#[derive(Clone, Debug, Default, Serialize)]
struct RefreshBuildStatus {
    last_event_count: usize,
    last_changed_paths: usize,
    last_rebuilt: usize,
    last_deleted: usize,
    last_database_written: bool,
    coalesced_event_count: usize,
    filtered_event_count: usize,
    overflow_count: usize,
    deduplicated_refresh_count: usize,
    last_noop_reason: Option<String>,
    phase_high_water_marks: BTreeMap<String, u64>,
    spill_bytes: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub(super) struct RefreshExecutionSettings {
    pub(super) spill_chunk_mib: u64,
    pub(super) max_parallelism: usize,
}
