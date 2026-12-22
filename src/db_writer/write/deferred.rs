use super::*;
pub(super) fn execute_deferred_index_copy(
    connection: &Connection<'_>,
    request: &LadybugWriteRequest,
    single: IndexKind,
) -> Result<(), NativeError> {
    schedule::visit_with(request, single, |step, kind| match step {
        Step::Node(i, s) | Step::Connector(i, s) => execute_copy(connection, request, i, s),
        Step::Index(table) => {
            super::super::statements::create_primary_index(connection, table, kind)?;
            super::queries::checkpoint(connection, &format!("primary-key index for {table}"))
        }
    })
}
