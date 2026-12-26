use super::*;
pub(super) fn execute_deferred_index_copy(
    connection: &Connection<'_>,
    request: &LadybugWriteRequest,
) -> Result<(), NativeError> {
    schedule::visit(request, |step| match step {
        Step::Node(i, s) | Step::Connector(i, s) => execute_copy(connection, request, i, s),
        Step::Index(table) => {
            super::super::statements::create_hash_index(connection, table)?;
            super::queries::checkpoint(connection, &format!("primary-key index for {table}"))
        }
    })
}
