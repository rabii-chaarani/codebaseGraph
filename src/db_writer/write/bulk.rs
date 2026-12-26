use super::*;
pub(super) fn disable_indexes(connection: &Connection<'_>) -> Result<(), NativeError> {
    connection
        .query("CALL enable_default_hash_index=false")
        .map_err(|error| {
            NativeError::Database(format!(
                "failed to disable eager primary-key indexes for bulk load: {error}"
            ))
        })?;

    Ok(())
}
pub(super) fn copy_all(
    connection: &Connection<'_>,
    request: &LadybugWriteRequest,
) -> Result<(), NativeError> {
    for (index, statement) in request.copy_statements.iter().enumerate() {
        execute_copy(connection, request, index, statement)?;
    }
    Ok(())
}
