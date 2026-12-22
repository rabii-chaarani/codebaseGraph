use super::*;

// Only called for the catalog emitted by the product. Never interpret
// caller-supplied SQL or change the order of arbitrary DDL.
pub(super) fn extract(request: &mut LadybugWriteRequest) -> Vec<String> {
    if connectors::connector_start(request) == request.copy_statements.len() {
        return Vec::new();
    }
    let (relations, initial) = std::mem::take(&mut request.schema_statements)
        .into_iter()
        .partition(|statement| statement.starts_with("CREATE REL TABLE "));
    request.schema_statements = initial;
    relations
}

pub(super) fn before(step: &Step<'_>, pending: &mut Vec<String>) -> Option<Vec<String>> {
    if matches!(step, Step::Connector(..)) && !pending.is_empty() {
        return Some(std::mem::take(pending));
    }
    None
}
