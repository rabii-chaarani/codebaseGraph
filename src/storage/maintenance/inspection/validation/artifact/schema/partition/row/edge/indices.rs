use super::{ByteSource, NumberKind, Scanner, TokenKind, ValidationIssue};

pub(super) fn read<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    index: usize,
) -> Result<(), ValidationIssue> {
    if index == 7 && scanner.peek()?.kind == TokenKind::Null {
        scanner.facts.producer_tokens = false;
    }
    scanner.number(NumberKind::I64, true)?;
    Ok(())
}
