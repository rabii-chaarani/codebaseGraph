use super::*;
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
