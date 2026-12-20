use super::*;
pub(super) fn load_runtime_extensions(
    connection: &Connection<'_>,
    statements: &[String],
) -> Result<(), NativeError> {
    for statement in statements {
        run_schema_query(connection, statement)?;
    }
    Ok(())
}

pub(super) fn copy_query_failure(
    index: usize,
    total: usize,
    statement: &str,
    error: impl std::fmt::Display,
) -> NativeError {
    NativeError::Database(format!(
        "COPY statement {}/{} ({}) failed: {error}; operation=COPY-query",
        index.saturating_add(1),
        total,
        copy_target(statement)
    ))
}

pub(super) fn checkpoint_failure(after: &str, error: impl std::fmt::Display) -> NativeError {
    NativeError::Database(format!(
        "checkpoint after {after} failed: {error}; operation=explicit-CHECKPOINT"
    ))
}

pub(super) fn checkpoint(connection: &Connection<'_>, after: &str) -> Result<(), NativeError> {
    connection
        .query("CHECKPOINT")
        .map_err(|error| checkpoint_failure(after, error))?;
    Ok(())
}
