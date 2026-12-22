use super::*;
pub(super) fn execute_deferred_index_copy(
    connection: &Connection<'_>,
    request: &LadybugWriteRequest,
    mut pending: Vec<String>,
) -> Result<(), NativeError> {
    schedule::visit(request, |step| {
        if let Some(statements) = relations::before(&step, &mut pending) {
            for statement in statements {
                run_schema_query(connection, &statement)?;
            }
        }
        match step {
            Step::Node(i, s) | Step::Connector(i, s) => execute_copy(connection, request, i, s),
            Step::Index(table) => {
                super::super::statements::create_hash_index(connection, table)?;
                super::queries::checkpoint(connection, &format!("primary-key index for {table}"))
            }
        }
    })
}
