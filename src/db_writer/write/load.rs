use super::*;
pub(super) fn execute(
    connection: &Connection<'_>,
    request: &LadybugWriteRequest,
    single: IndexKind,
) -> Result<(), NativeError> {
    if request.defer_hash_indexes {
        bulk::disable_indexes(connection)?;
    }
    let phases = statement_phases(request.include_fts, &request.schema_statements);
    for statement in phases.pre_copy {
        run_schema_query(connection, statement)?;
    }
    if request.defer_hash_indexes {
        execute_deferred_index_copy(connection, request, single)?;
    } else {
        bulk::copy_all(connection, request)?;
    }
    for statement in phases.post_copy {
        run_schema_query(connection, statement)?;
    }
    Ok(())
}
