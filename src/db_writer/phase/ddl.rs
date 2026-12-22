use super::*;
pub(super) fn schema(
    connection: &Connection<'_>,
    defer_hash_indexes: bool,
    statements: &[String],
) -> Result<(), NativeError> {
    if defer_hash_indexes {
        connection
            .query("CALL enable_default_hash_index=false")
            .map_err(|error| {
                NativeError::Database(format!(
                    "failed to disable eager primary-key indexes for bulk load: {error}"
                ))
            })?;
    }
    for statement in statements {
        run_schema_query(connection, statement)?;
    }
    checkpoint(connection, "schema creation")
}

pub(super) fn index(
    connection: &Connection<'_>,
    table: &str,
    kind: super::super::statements::IndexKind,
) -> Result<(), NativeError> {
    super::super::statements::create_primary_index(connection, table, kind)?;
    checkpoint(connection, &format!("primary-key index for {table}"))
}
