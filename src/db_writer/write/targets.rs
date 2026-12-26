use super::copy_target;

pub(super) fn node_table_name(statement: &str) -> Option<&str> {
    let table = copy_target(statement)
        .strip_prefix('`')?
        .strip_suffix('`')?;
    if table.starts_with("FROM_") || table.starts_with("TO_") {
        return None;
    }
    table
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        .then_some(table)
}
