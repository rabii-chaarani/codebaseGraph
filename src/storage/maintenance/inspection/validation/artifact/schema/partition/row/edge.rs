use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, NumberKind, TokenKind, ValidationIssue,
};

use super::project;

mod fields;
mod indices;

const FIELDS: &[&str] = &[
    "id",
    "edge_type",
    "source_id",
    "target_id",
    "kind",
    "confidence",
    "field_name",
    "child_index",
    "line_start",
    "line_end",
    "byte_start",
    "byte_end",
    "metadata",
];
pub(super) fn read<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    ordinal: u64,
) -> Result<(), ValidationIssue> {
    let required = ((1 << FIELDS.len()) - 1) & !((1 << 6) | (1 << 7));
    project::read(scanner, FIELDS, required, 1, ordinal, fields::scan)
}
