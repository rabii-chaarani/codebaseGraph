use crate::storage::maintenance::inspection::validation::{compare, ByteSource, ValidationIssue};

use super::super::Row;
use std::cmp::Ordering;

pub(super) fn check<S: ByteSource + ?Sized>(source: &S, r: Row) -> Result<(), ValidationIssue> {
    if r.domain >= 2 {
        if r.raw != 1 || r.declared != 0 || r.maps != 0 {
            return Err(ValidationIssue::RawRowsDiffer);
        }
    } else if r.raw == 0
        || r.raw != r.declared
        || r.maps != 1
        || compare(source, r.raw_kind, r.map_kind)? != Ordering::Equal
    {
        return Err(ValidationIssue::RawRowsDiffer);
    }
    Ok(())
}
