use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    compare, ByteSource, JoinEvent, JoinKind, JsonToken, ValidationIssue,
};

use super::frames::Nesting;
use std::cmp::Ordering;

pub(super) fn observe<S: ByteSource + ?Sized>(
    scanner: &mut Scanner<'_, S>,
    frames: &mut Nesting<'_>,
    token: JsonToken,
    key: bool,
) -> Result<(), ValidationIssue> {
    let span = scanner.producer_span(token.start, token.end)?;
    if key {
        let (domain, previous) = frames.key(span)?;
        if let Some(previous) = previous {
            scanner.facts.metadata_keys_sorted &=
                compare(scanner.source, previous, span)? == Ordering::Less;
        }
        (scanner.emit)(JoinEvent {
            domain,
            id: span,
            kind: JoinKind::UniqueKey,
        })?;
    }
    Ok(())
}
