mod item;
mod order;

use super::{ByteSource, Scanner, ValidationIssue};
use crate::storage::maintenance::inspection::validation::TokenKind;
#[derive(Clone, Copy)]
pub(super) enum Declaration {
    Id,
    Type,
}

pub(super) fn scan<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    domain: u64,
    form: Declaration,
) -> Result<(), ValidationIssue> {
    let (start, end) = match form {
        Declaration::Id => (TokenKind::ArrayStart, TokenKind::ArrayEnd),
        Declaration::Type => (TokenKind::ObjectStart, TokenKind::ObjectEnd),
    };
    scanner.expect(start)?;
    let mut previous = None;
    while scanner.peek()?.kind != end {
        previous = Some(item::read(scanner, domain, form, previous)?);
    }
    scanner.token()?;
    if previous.is_none() {
        scanner.facts.producer_tokens = false;
    }
    Ok(())
}
