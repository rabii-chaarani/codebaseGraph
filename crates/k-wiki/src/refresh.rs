//! Incremental wiki refresh coordination.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};
use std::time::Duration;

use crate::{
    diagnostic::Diagnostic,
    projection::{BundleDependencyIndex, BundleInvalidation},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryChange {
    pub bundle_id: String,
    pub path: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BundleRefreshPlan {
    pub bundle_id: String,
    pub changed_paths: Vec<String>,
    pub invalidation: BundleInvalidation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefreshLease {
    pub sequence: u64,
    pub bundles: Vec<BundleRefreshPlan>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RefreshCompletion {
    Success,
    Failure { diagnostics: Vec<Diagnostic> },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RepositoryEvent {
    Created { path: String },
    Modified { path: String },
    Renamed { from: String, to: String },
    Deleted { path: String },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WatchedBundle {
    pub bundle_id: String,
    pub root: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefreshFailure {
    pub code: String,
    pub retryable: bool,
}

pub trait GraphRefreshConsumer {
    fn refresh_graph(&mut self, changed_paths: &[String]) -> Result<(), RefreshFailure>;
}

pub trait WikiRefreshConsumer {
    fn refresh_wiki(&mut self, changes: &[RepositoryChange]) -> Result<(), RefreshFailure>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConsumerRefreshStatus {
    Skipped,
    Succeeded,
    Failed { code: String, retryable: bool },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsumerRefreshReport {
    pub changed_paths: Vec<String>,
    pub status: ConsumerRefreshStatus,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoordinatedRefreshReport {
    pub generation: u64,
    pub graph: ConsumerRefreshReport,
    pub wiki: ConsumerRefreshReport,
}

/// Coalesces one repository event stream before independently dispatching graph
/// and wiki refresh work.
pub struct CoordinatedRefresh {
    debounce: Duration,
    bundles: Vec<WatchedBundle>,
    pending_paths: BTreeSet<String>,
    last_event_at: Option<Duration>,
    generation: u64,
}

#[derive(Default)]
pub struct RefreshCoordinator {
    next_sequence: u64,
    active_sequence: Option<u64>,
    pending: BTreeMap<String, BTreeSet<String>>,
    last_failure: Vec<Diagnostic>,
}

#[cfg(feature = "graph-context")]
#[derive(Debug)]
pub struct PublicGraphRefreshConsumer {
    api: codebase_graph::api::CodebaseGraphApi,
    repository_root: std::path::PathBuf,
}

mod consumers;
mod debounce;
mod flush;
#[cfg(feature = "graph-context")]
mod graph;
mod lease;
mod paths;
mod planning;
mod queue;
mod routing;
#[cfg(test)]
mod tests;
mod watch;
