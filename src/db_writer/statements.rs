use crate::error::NativeError;
use lbug::Connection;

pub(super) fn run_schema_query(
    connection: &Connection<'_>,
    statement: &str,
) -> Result<(), NativeError> {
    connection
        .query(statement)
        .map(|_| ())
        .map_err(|error| NativeError::Database(error.to_string()))
}

pub(super) fn copy_target(statement: &str) -> &str {
    statement
        .trim_start()
        .strip_prefix("COPY ")
        .and_then(|copy| copy.split_once(" FROM ").map(|(target, _)| target))
        .unwrap_or("unknown target")
}

#[derive(Clone, Copy)]
pub(super) enum IndexKind {
    Hash,
    Art,
}

pub(super) fn create_primary_index(
    connection: &Connection<'_>,
    table: &str,
    kind: IndexKind,
) -> Result<(), NativeError> {
    let kind = match kind {
        IndexKind::Hash => "HASH",
        IndexKind::Art => "ART",
    };
    let statement = format!(
        "CREATE {kind} INDEX `pk_{table}_id` IF NOT EXISTS FOR (node:`{table}`) ON (node.id)"
    );
    connection.query(&statement).map_err(|error| {
        NativeError::Database(format!(
            "failed to build primary-key index for node table {table}: {error}"
        ))
    })?;
    Ok(())
}
