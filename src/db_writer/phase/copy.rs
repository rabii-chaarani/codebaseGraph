use super::*;
pub(super) fn copy(
    connection: &Connection<'_>,
    index: usize,
    total: usize,
    statement: &str,
    runtime_loads: &[String],
) -> Result<(), NativeError> {
    load_runtime_extensions(connection, runtime_loads)?;
    connection
        .query(statement)
        .map_err(|error| copy_query_failure(index, total, statement, error))?;
    checkpoint(
        connection,
        &format!(
            "COPY statement {}/{} ({})",
            index + 1,
            total,
            copy_target(statement)
        ),
    )
}
