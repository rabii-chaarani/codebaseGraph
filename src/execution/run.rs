mod collect;
mod events;
mod failure;
use failure::Failure;
mod metrics;
mod output;
mod planned;
mod progress;
mod summary;
use super::parallel::build_execution_plan;
use super::timing::elapsed_seconds;
use crate::artifact_store::{ArtifactExpectations, ArtifactStore};
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use crate::protocol::{
    GraphSummary, ManifestEntry, NativeSyntaxMaterializationRequest,
    NativeSyntaxMaterializationResponse, ProgressEvent,
};
use crate::{scan, search_index, staging_writer};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

#[cfg(test)]
thread_local! {
    static OPERATION_FINISHED_HOOK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

pub fn execute_materialization_pipeline(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<NativeSyntaxMaterializationResponse, NativeError> {
    execute(request).map_err(|failure| failure.0)
}

pub(crate) fn execute_for_publication(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    execute(request).map_err(failure::terminal)
}

fn execute(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<NativeSyntaxMaterializationResponse, Failure> {
    // Keep use ownership over scan, artifact persistence, sidecar construction,
    // native helper lifetimes and final result assembly.
    let _artifact_use =
        crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease::acquire_shared(
            &request.resolved_artifact_root(),
        )?;
    let _database_use =
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            Path::new(&request.db_path),
        )?;
    let mut phase_timings = BTreeMap::new();
    let scan_started = Instant::now();
    let scan = scan::scan_sources(request).map_err(failure::scan)?;
    phase_timings.insert("scan_seconds".to_string(), elapsed_seconds(scan_started));
    let result = execute_scanned_materialization(scan, phase_timings);
    #[cfg(test)]
    OPERATION_FINISHED_HOOK.with(|hook| {
        if let Some(hook) = hook.borrow_mut().take() {
            hook();
        }
    });
    result
}

mod entry;
mod reload;
mod response;
mod scanned;
mod stage;
mod staged;
use scanned::execute_scanned_materialization;
mod load;
use load::load_planned_partition;
#[cfg(test)]
fn unique_manifest_ids(
    entries: &BTreeMap<String, crate::protocol::ManifestEntry>,
    ids: impl Fn(&crate::protocol::ManifestEntry) -> &[String],
) -> usize {
    entries
        .values()
        .flat_map(|entry| ids(entry).iter().cloned())
        .collect::<BTreeSet<_>>()
        .len()
}

mod limits;
#[cfg(test)]
mod tests;
