mod bulk;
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
    let _database_use =
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            Path::new(&request.db_path),
        )?;
    if phase_worker_available() {
        write_database_isolated(&request)
    } else {
        write_database_once(&request)?;
        Ok(LadybugWriteMetrics::default())
    }
}

mod candidate;
mod direct;
mod queries;
mod targets;
use candidate::prepare_candidate;
use direct::write_database_once;
use queries::{create_hash_index, execute_copy, run_schema_query};
use targets::{copy_target, node_table_name};
fn write_database_isolated(
    request: &LadybugWriteRequest,
) -> Result<LadybugWriteMetrics, NativeError> {
    write_database_isolated_with(request, run_phase)
}

fn write_database_isolated_with(
    request: &LadybugWriteRequest,
    mut execute: impl FnMut(&LadybugWriteRequest, LadybugWritePhase) -> Result<u64, NativeError>,
) -> Result<LadybugWriteMetrics, NativeError> {
    prepare_candidate(request)?;
    let phases = statement_phases(request.include_fts, &request.schema_statements);
    let pre_copy = phases
        .pre_copy
        .iter()
        .map(|statement| (*statement).to_string())
        .collect::<Vec<_>>();
    let runtime_loads = pre_copy
        .iter()
        .filter(|statement| {
            statement
                .trim_start()
                .get(.."LOAD ".len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("LOAD "))
        })
        .cloned()
        .collect::<Vec<_>>();
    // Parsing, external sorting, and sidecar construction can leave free pages
    // resident in the parent allocator. Return them before the first Ladybug
    // child so the combined parent+child RSS supervisor measures live work.
    release_unused_allocator_pages();
    let mut high_water_bytes = execute(
        request,
        LadybugWritePhase::Schema {
            defer_hash_indexes: request.defer_hash_indexes,
            statements: pre_copy,
        },
    )?;

    let connector_start = if request.defer_hash_indexes {
        request
            .copy_statements
            .iter()
            .position(|statement| node_table_name(statement).is_none())
            .unwrap_or(request.copy_statements.len())
    } else {
        request.copy_statements.len()
    };
    let early_index_tables =
        tables_requiring_early_index(&request.copy_statements[..connector_start])?;
    let mut node_tables = BTreeSet::new();
    let mut indexed_tables = BTreeSet::new();
    for (index, statement) in request.copy_statements[..connector_start]
        .iter()
        .enumerate()
    {
        high_water_bytes = high_water_bytes.max(execute(
            request,
            copy_phase(request, index, statement, &runtime_loads),
        )?);
        if request.defer_hash_indexes {
            let table = node_table_name(statement).ok_or_else(|| {
                NativeError::InvalidInput(format!(
                    "node COPY statement has an unsupported target: {}",
                    copy_target(statement)
                ))
            })?;
            if early_index_tables.contains(table) {
                if indexed_tables.insert(table.to_string()) {
                    high_water_bytes = high_water_bytes.max(execute(
                        request,
                        LadybugWritePhase::Index {
                            table: table.to_string(),
                        },
                    )?);
                }
            } else {
                node_tables.insert(table.to_string());
            }
        }
    }
    for table in node_tables {
        high_water_bytes =
            high_water_bytes.max(execute(request, LadybugWritePhase::Index { table })?);
    }
    for (offset, statement) in request.copy_statements[connector_start..]
        .iter()
        .enumerate()
    {
        high_water_bytes = high_water_bytes.max(execute(
            request,
            copy_phase(request, connector_start + offset, statement, &[]),
        )?);
    }
    for statement in phases.post_copy {
        high_water_bytes = high_water_bytes.max(execute(
            request,
            LadybugWritePhase::PostCopy {
                statement: statement.to_string(),
                runtime_loads: runtime_loads.clone(),
            },
        )?);
    }
    Ok(LadybugWriteMetrics { high_water_bytes })
}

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

fn execute_deferred_index_copy(
    connection: &Connection<'_>,
    request: &LadybugWriteRequest,
) -> Result<(), NativeError> {
    let connector_start = request
        .copy_statements
        .iter()
        .position(|statement| node_table_name(statement).is_none())
        .unwrap_or(request.copy_statements.len());
    let early_index_tables =
        tables_requiring_early_index(&request.copy_statements[..connector_start])?;
    let mut node_tables = BTreeSet::new();
    let mut indexed_tables = BTreeSet::new();
    for (index, statement) in request.copy_statements[..connector_start]
        .iter()
        .enumerate()
    {
        execute_copy(connection, request, index, statement)?;
        let table = node_table_name(statement).ok_or_else(|| {
            NativeError::InvalidInput(format!(
                "node COPY statement has an unsupported target: {}",
                copy_target(statement)
            ))
        })?;
        if early_index_tables.contains(table) {
            if indexed_tables.insert(table.to_string()) {
                create_hash_index(connection, table)?;
            }
        } else {
            node_tables.insert(table.to_string());
        }
    }
    for table in node_tables {
        create_hash_index(connection, &table)?;
    }
    for (index, statement) in request.copy_statements[connector_start..]
        .iter()
        .enumerate()
    {
        execute_copy(connection, request, connector_start + index, statement)?;
    }
    Ok(())
}

fn tables_requiring_early_index(
    node_copy_statements: &[String],
) -> Result<BTreeSet<String>, NativeError> {
    let mut seen = BTreeSet::new();
    let mut repeated = BTreeSet::new();
    for statement in node_copy_statements {
        let table = node_table_name(statement).ok_or_else(|| {
            NativeError::InvalidInput(format!(
                "node COPY statement has an unsupported target: {}",
                copy_target(statement)
            ))
        })?;
        if !seen.insert(table.to_string()) {
            repeated.insert(table.to_string());
        }
    }
    Ok(repeated)
}

#[cfg(test)]
#[test]
fn node_targets_exclude_connector_tables() {
    assert_eq!(targets::node_table_name("COPY `TO_File` FROM x"), None);
}
mod load;
#[cfg(test)]
mod tests;
