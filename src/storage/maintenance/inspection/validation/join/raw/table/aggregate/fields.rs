use crate::storage::maintenance::inspection::validation::{JoinKind, ValidationIssue};

use super::Row;

mod ordinal;

pub(super) fn apply(row: &mut Row, kind: JoinKind) -> Result<(), ValidationIssue> {
    match kind {
        JoinKind::Raw { ordinal, kind } => {
            row.raw = row.raw.checked_add(1).ok_or(ValidationIssue::Overflow)?;
            ordinal::retain(row, ordinal, kind);
        }
        JoinKind::DeclaredId => {
            row.declared = row
                .declared
                .checked_add(1)
                .ok_or(ValidationIssue::Overflow)?
        }
        JoinKind::DeclaredType { kind } => {
            row.maps = row.maps.checked_add(1).ok_or(ValidationIssue::Overflow)?;
            row.map_kind = kind;
        }
        JoinKind::UniqueKey => row.raw = row.raw.checked_add(1).ok_or(ValidationIssue::Overflow)?,
    }
    Ok(())
}
