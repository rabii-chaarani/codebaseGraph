use crate::storage::maintenance::inspection::validation::Span;

use super::Row;

pub(super) fn retain(row: &mut Row, ordinal: u64, kind: Span) {
    if row.raw == 1 || ordinal >= row.ordinal {
        row.ordinal = ordinal;
        row.raw_kind = kind;
    }
}
