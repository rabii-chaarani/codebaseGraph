use crate::storage::maintenance::inspection::validation::{ByteSource, ValidationIssue};

use super::{Row, Table};
use std::cmp::Ordering;

pub(in super::super) fn largest<S: ByteSource + ?Sized>(
    source: &S,
    table: &Table,
) -> Result<Option<(usize, Row)>, ValidationIssue> {
    let mut largest = None;
    for i in 0..table.capacity {
        let row = table.row(i);
        if !row.occupied {
            continue;
        }
        let greater = match largest {
            None => true,
            Some((_, previous)) => row.order(source, previous)? == Ordering::Greater,
        };
        if greater {
            largest = Some((i, row));
        }
    }
    Ok(largest)
}
