use super::{ByteSource, Declaration, Scanner, ValidationIssue};
use crate::storage::maintenance::inspection::validation::{JoinEvent, JoinKind, Span};
pub(super) fn read<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    domain: u64,
    form: Declaration,
    previous: Option<Span>,
) -> Result<Span, ValidationIssue> {
    let id = match form {
        Declaration::Id => scanner.string()?,
        Declaration::Type => scanner.key()?,
    };
    super::order::check(form, scanner.source, previous, id)?;
    let kind = match form {
        Declaration::Id => JoinKind::DeclaredId,
        Declaration::Type => JoinKind::DeclaredType {
            kind: scanner.string()?,
        },
    };
    (scanner.emit)(JoinEvent { domain, id, kind })?;
    Ok(id)
}
