use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, NumberKind, TokenKind, ValidationIssue,
};

mod fields;
pub(super) use fields::scan as field;
mod indices;

pub(super) const FIELDS: &[&str] = &[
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
pub(super) const OPTIONAL: u64 = (1 << 6) | (1 << 7);
