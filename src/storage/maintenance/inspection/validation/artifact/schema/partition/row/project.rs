use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, JoinEvent, JoinKind, ValidationIssue,
};

pub(super) fn read<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    names: &[&str],
    optional: u64,
    domain: u64,
    ordinal: u64,
    field: impl Fn(&mut Scanner<'_, S>, usize) -> Result<(), ValidationIssue>,
) -> Result<(), ValidationIssue> {
    let required = ((1u64 << names.len()) - 1) & !optional;
    let mut id = None;
    let mut kind = None;
    scanner.object(names, required, |scanner, index| {
        match index {
            0 => id = Some(scanner.string()?),
            1 => kind = Some(scanner.string()?),
            _ => field(scanner, index)?,
        }
        Ok(())
    })?;
    (scanner.emit)(JoinEvent {
        domain,
        id: id.ok_or(ValidationIssue::Schema)?,
        kind: JoinKind::Raw {
            ordinal,
            kind: kind.ok_or(ValidationIssue::Schema)?,
        },
    })
}
