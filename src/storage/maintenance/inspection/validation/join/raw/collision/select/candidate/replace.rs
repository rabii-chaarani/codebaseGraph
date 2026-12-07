use crate::storage::maintenance::inspection::validation::ValidationIssue;

use super::{largest, ByteSource, Ordering, Row, Table};

pub(super) fn greatest<S: ByteSource + ?Sized>(
    source: &S,
    table: &mut Table,
    key: Row,
) -> Result<bool, ValidationIssue> {
    let (index, last) = largest(source, table)?.ok_or(ValidationIssue::RawRowsDiffer)?;
    if key.order(source, last)? == Ordering::Less {
        table.put(index, key);
    }
    Ok(false)
}
