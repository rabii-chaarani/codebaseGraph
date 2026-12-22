mod bulk;
mod connectors;
mod nodes;
use super::extensions::preseed_ladybug_extensions;
use super::phase::{
    phase_worker_available, run_isolated_phase, LadybugWritePhase, LadybugWritePhaseRequest,
};
use super::request::{LadybugWriteMetrics, LadybugWriteRequest};
use super::rss::release_unused_allocator_pages;
use super::schema::statement_phases;
use super::{connect_ladybug_database, open_ladybug_database_with_threads};
use crate::error::NativeError;
use lbug::Connection;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub fn write_database(request: LadybugWriteRequest) -> Result<(), NativeError> {
    write_database_with_metrics(request).map(|_| ())
}

pub fn write_database_with_metrics(
    request: LadybugWriteRequest,
) -> Result<LadybugWriteMetrics, NativeError> {
    write_staged_database(request, false)
}

mod relations;
pub(crate) fn write_staged_database(
    mut request: LadybugWriteRequest,
    generated: bool,
) -> Result<LadybugWriteMetrics, NativeError> {
    let pending = if generated {
        relations::extract(&mut request)
    } else {
        Vec::new()
    };
    let _database_use =
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            Path::new(&request.db_path),
        )?;
    if phase_worker_available() {
        isolate::run(&request, pending, run_phase)
    } else {
        write_database_once(&request, pending)?;
        Ok(LadybugWriteMetrics::default())
    }
}

mod candidate;
mod direct;
mod queries;
mod targets;
use super::statements::{copy_target, run_schema_query};
use candidate::prepare_candidate;
use direct::write_database_once;
use queries::execute_copy;
use targets::node_table_name;

enum Step<'a> {
    Node(usize, &'a str),
    Connector(usize, &'a str),
    Index(&'a str),
}
#[derive(Default)]
struct Indexes {
    early: BTreeSet<String>,
    done: BTreeSet<String>,
    pending: BTreeSet<String>,
}
mod indexes;
mod isolate;
mod schedule;
mod schema;
use indexes::tables_requiring_early_index;
#[cfg(test)]
use isolate::write_database_isolated_with;
fn phase_request(
    request: &LadybugWriteRequest,
    phase: LadybugWritePhase,
) -> LadybugWritePhaseRequest {
    LadybugWritePhaseRequest::new(&request.db_path, request.max_num_threads, phase)
}

fn copy_phase(
    request: &LadybugWriteRequest,
    index: usize,
    statement: &str,
    runtime_loads: &[String],
) -> LadybugWritePhase {
    LadybugWritePhase::Copy {
        index,
        total: request.copy_statements.len(),
        statement: statement.to_string(),
        runtime_loads: runtime_loads.to_vec(),
    }
}

fn run_phase(request: &LadybugWriteRequest, phase: LadybugWritePhase) -> Result<u64, NativeError> {
    run_isolated_phase(&phase_request(request, phase))
}

mod deferred;
use deferred::execute_deferred_index_copy;

mod load;
#[cfg(test)]
mod tests;
