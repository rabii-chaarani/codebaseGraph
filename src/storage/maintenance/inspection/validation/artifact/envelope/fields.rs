use super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, NumberKind, ValidationIssue,
};

pub(super) const NAMES: &[&str] = &[
    "format_version",
    "artifact_key",
    "partition_payload_sha256",
    "partition",
];

pub(super) fn read<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    index: usize,
) -> Result<(), ValidationIssue> {
    match index {
        0 => {
            if scanner.number(NumberKind::U64, false)? != Some(scanner.source.artifact_version()) {
                return Err(ValidationIssue::Schema);
            }
        }
        1 => scanner.facts.key = scanner.hex_string()?,
        2 => scanner.facts.payload_digest = scanner.hex_string()?,
        3 => scanner.partition()?,
        _ => unreachable!(),
    }
    Ok(())
}
