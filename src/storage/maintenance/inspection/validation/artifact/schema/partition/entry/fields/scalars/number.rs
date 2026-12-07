use super::{ByteSource, NumberKind, Scanner, ValidationIssue};

pub(super) fn count<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
) -> Result<u64, ValidationIssue> {
    scanner
        .number(NumberKind::U64, false)?
        .ok_or(ValidationIssue::Numeric)
}
