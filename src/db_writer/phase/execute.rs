use super::super::statements::IndexKind;
use super::*;
pub(super) fn execute_phase(request: &LadybugWritePhaseRequest) -> Result<(), NativeError> {
    let database =
        open_ladybug_database_with_threads(&request.db_path, false, request.max_num_threads)?;
    let connection = connect_ladybug_database(&database)?;
    match &request.phase {
        LadybugWritePhase::Schema {
            defer_hash_indexes,
            statements,
        } => ddl::schema(&connection, *defer_hash_indexes, statements),
        LadybugWritePhase::Copy {
            index,
            total,
            statement,
            runtime_loads,
        } => copy::copy(&connection, *index, *total, statement, runtime_loads),
        LadybugWritePhase::Index { table } => ddl::index(&connection, table, IndexKind::Hash),
        LadybugWritePhase::ArtIndex { table } => ddl::index(&connection, table, IndexKind::Art),
        LadybugWritePhase::PostCopy {
            statement,
            runtime_loads,
        } => {
            load_runtime_extensions(&connection, runtime_loads)?;
            run_schema_query(&connection, statement)?;
            checkpoint(&connection, "post-COPY schema creation")
        }
    }
}
