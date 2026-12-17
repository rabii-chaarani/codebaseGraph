use super::*;

impl Indexes {
    pub(super) fn record<'a>(
        &mut self,
        statement: &'a str,
    ) -> Result<Option<&'a str>, NativeError> {
        let table = target(statement)?;
        if self.early.contains(table) {
            return Ok(self.done.insert(table.to_string()).then_some(table));
        }
        self.pending.insert(table.into());
        Ok(None)
    }
}
fn target(statement: &str) -> Result<&str, NativeError> {
    node_table_name(statement).ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "node COPY statement has an unsupported target: {}",
            copy_target(statement)
        ))
    })
}
pub(super) fn tables_requiring_early_index(
    node_copy_statements: &[String],
) -> Result<BTreeSet<String>, NativeError> {
    let mut seen = BTreeSet::new();
    let mut repeated = BTreeSet::new();
    for statement in node_copy_statements {
        let table = target(statement)?;
        if !seen.insert(table.to_string()) {
            repeated.insert(table.to_string());
        }
    }
    Ok(repeated)
}
