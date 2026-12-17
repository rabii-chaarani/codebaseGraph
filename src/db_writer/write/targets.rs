pub(super) fn copy_target(statement: &str) -> &str {
    statement
        .trim_start()
        .strip_prefix("COPY ")
        .and_then(|copy| copy.split_once(" FROM ").map(|(target, _)| target))
        .unwrap_or("unknown target")
}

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
