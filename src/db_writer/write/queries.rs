use super::*;
pub(super) fn create_hash_index(
    connection: &Connection<'_>,
    table: &str,
) -> Result<(), NativeError> {
    let statement = format!(
        "CREATE HASH INDEX `pk_{table}_id` IF NOT EXISTS FOR (node:`{table}`) ON (node.id)"
    );
    connection.query(&statement).map_err(|error| {
        NativeError::Database(format!(
            "failed to build primary-key index for node table {table}: {error}"
        ))
    })?;
    checkpoint(connection, &format!("primary-key index for {table}"))
}

pub(super) fn execute_copy(
    connection: &Connection<'_>,
    request: &LadybugWriteRequest,
    index: usize,
    statement: &str,
) -> Result<(), NativeError> {
    connection.query(statement).map_err(|error| {
        NativeError::Database(format!(
            "COPY statement {}/{} ({}) failed: {error}",
            index + 1,
            request.copy_statements.len(),
            copy_target(statement)
        ))
    })?;
    checkpoint(
        connection,
        &format!(
            "COPY statement {}/{} ({})",
            index + 1,
            request.copy_statements.len(),
            copy_target(statement)
        ),
    )
}

pub(super) fn checkpoint(connection: &Connection<'_>, after: &str) -> Result<(), NativeError> {
    connection.query("CHECKPOINT").map_err(|error| {
        NativeError::Database(format!("checkpoint after {after} failed: {error}"))
    })?;
    Ok(())
}
pub(super) fn run_schema_query(
    connection: &Connection<'_>,
    statement: &str,
) -> Result<(), NativeError> {
    connection
        .query(statement)
        .map(|_| ())
        .map_err(|error| NativeError::Database(error.to_string()))
}
