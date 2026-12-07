use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, NumberKind, ValidationIssue,
};

use super::project;

const FIELDS: &[&str] = &[
    "id",
    "table",
    "label",
    "kind",
    "language",
    "grammar_version",
    "path",
    "qualified_name",
    "scope_id",
    "line_start",
    "line_end",
    "byte_start",
    "byte_end",
    "tree_sitter_node_type",
    "capture_name",
    "summary",
    "metadata",
];
pub(super) fn read<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    ordinal: u64,
) -> Result<(), ValidationIssue> {
    let required = ((1 << FIELDS.len()) - 1) & !(1 << 5);
    project::read(scanner, FIELDS, required, 0, ordinal, field)
}

fn field<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    index: usize,
) -> Result<(), ValidationIssue> {
    match index {
        5 => scanner.optional_string()?,
        9..=12 => {
            scanner.number(NumberKind::I64, true)?;
        }
        16 => scanner.metadata()?,
        _ => {
            scanner.string()?;
        }
    }
    Ok(())
}
