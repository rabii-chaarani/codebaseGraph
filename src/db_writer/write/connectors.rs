use super::*;
pub(super) fn connector_start(request: &LadybugWriteRequest) -> usize {
    if request.defer_hash_indexes {
        request
            .copy_statements
            .iter()
            .position(|statement| node_table_name(statement).is_none())
            .unwrap_or(request.copy_statements.len())
    } else {
        request.copy_statements.len()
    }
}
