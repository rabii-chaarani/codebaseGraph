use crate::storage::maintenance::inspection::validation::{JoinEvent, ValidationIssue};

use super::{largest, Row, Table};
use crate::storage::maintenance::inspection::validation::ByteSource;
use std::cmp::Ordering;

mod replace;

pub(super) fn observe<S: ByteSource + ?Sized>(
    source: &S,
    table: &mut Table,
    event: JoinEvent,
    hash: [u8; 32],
    lower: Option<Row>,
) -> Result<bool, ValidationIssue> {
    let key = Row::key(event, hash);
    if let Some(lower) = lower {
        if key.order(source, lower)? != Ordering::Greater {
            return Ok(false);
        }
    }
    match table.find(source, event, hash)? {
        Ok(_) => Ok(false),
        Err(index) if index < table.capacity => {
            table.put(index, key);
            Ok(true)
        }
        Err(_) => replace::greatest(source, table, key),
    }
}
